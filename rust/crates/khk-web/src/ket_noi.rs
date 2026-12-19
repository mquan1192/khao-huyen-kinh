//! Nhận kết nối: trần số kết nối mở cùng lúc (quá trần thì đóng ngay, như `Server.process_request`
//! của `web/server.py`) và thời gian chờ đọc / ghi socket (`KHK_IO_TIMEOUT_S`, chống slowloris).
//!
//! Thời gian chờ đọc tạm ngưng khi một yêu cầu trên kết nối đó đang chờ chỗ tính hoặc đang tính
//! (bản Python không đọc socket lúc đó), nên phép tính chờ lâu không làm rớt kết nối.

use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::{Instant, Sleep};

/// Thông tin một kết nối cho phần xử lý: địa chỉ người gửi và cờ "đang xử lý".
#[derive(Clone, Debug)]
pub struct KetNoi {
    /// Địa chỉ TCP của người gửi.
    pub dia_chi: SocketAddr,
    dang_xu_ly: Arc<AtomicUsize>,
}

impl KetNoi {
    /// Đánh dấu đang xử lý một yêu cầu cho tới khi giá trị trả về bị bỏ.
    pub(crate) fn bat_dau(&self) -> DangXuLy {
        self.dang_xu_ly.fetch_add(1, Ordering::SeqCst);
        DangXuLy(Arc::clone(&self.dang_xu_ly))
    }
}

/// Cờ "đang xử lý" của một kết nối; bỏ giá trị là xong.
#[derive(Debug)]
pub(crate) struct DangXuLy(Arc<AtomicUsize>);

impl Drop for DangXuLy {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Connected<IncomingStream<'_, NhanKetNoi>> for KetNoi {
    fn connect_info(stream: IncomingStream<'_, NhanKetNoi>) -> Self {
        stream.remote_addr().clone()
    }
}

/// Bộ nhận kết nối có trần và thời gian chờ.
pub struct NhanKetNoi {
    tcp: TcpListener,
    cho: Arc<Semaphore>,
    cho_doc_ghi: Duration,
}

impl fmt::Debug for NhanKetNoi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NhanKetNoi")
            .field("tcp", &self.tcp)
            .field("cho_doc_ghi", &self.cho_doc_ghi)
            .finish_non_exhaustive()
    }
}

impl NhanKetNoi {
    /// Bọc một `TcpListener` đã mở.
    pub fn new(tcp: TcpListener, ket_noi_toi_da: usize, cho_doc_ghi: Duration) -> Self {
        Self {
            tcp,
            cho: Arc::new(Semaphore::new(ket_noi_toi_da.min(Semaphore::MAX_PERMITS))),
            cho_doc_ghi,
        }
    }
}

impl Listener for NhanKetNoi {
    type Io = Socket;
    type Addr = KetNoi;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            let Ok((tcp, dia_chi)) = self.tcp.accept().await else {
                // Hết mô tả tệp hay lỗi tạm: chờ một chút rồi nhận tiếp (như axum).
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            };
            let Ok(cho) = Arc::clone(&self.cho).try_acquire_owned() else {
                drop(tcp); // quá trần: đóng ngay, không xử lý
                continue;
            };
            let dang_xu_ly = Arc::new(AtomicUsize::new(0));
            let io = Socket {
                tcp,
                _cho: cho,
                cho_doc_ghi: self.cho_doc_ghi,
                hen_doc: None,
                hen_ghi: None,
                dang_xu_ly: Arc::clone(&dang_xu_ly),
            };
            return (
                io,
                KetNoi {
                    dia_chi,
                    dang_xu_ly,
                },
            );
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(KetNoi {
            dia_chi: self.tcp.local_addr()?,
            dang_xu_ly: Arc::default(),
        })
    }
}

/// Socket có thời gian chờ cho mỗi lần đọc / ghi; giữ một chỗ trong trần kết nối.
pub struct Socket {
    tcp: TcpStream,
    _cho: OwnedSemaphorePermit,
    cho_doc_ghi: Duration,
    hen_doc: Option<Pin<Box<Sleep>>>,
    hen_ghi: Option<Pin<Box<Sleep>>>,
    dang_xu_ly: Arc<AtomicUsize>,
}

impl fmt::Debug for Socket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Socket")
            .field("tcp", &self.tcp)
            .finish_non_exhaustive()
    }
}

fn het_gio() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "hết thời gian chờ socket")
}

/// Khi hẹn giờ đọc / ghi đến hạn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KhiDenHan {
    /// Báo hết giờ.
    Bao,
    /// Lùi hẹn (máy chủ đang xử lý yêu cầu trên kết nối này).
    GiaHan,
}

/// Kiểm hẹn giờ của một thao tác đang chờ.
fn kiem_hen(
    hen: &mut Option<Pin<Box<Sleep>>>,
    cho: Duration,
    khi: KhiDenHan,
    cx: &mut Context<'_>,
) -> Poll<io::Error> {
    let h = hen.get_or_insert_with(|| Box::pin(tokio::time::sleep(cho)));
    loop {
        match h.as_mut().poll(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(()) if khi == KhiDenHan::GiaHan => h.as_mut().reset(Instant::now() + cho),
            Poll::Ready(()) => return Poll::Ready(het_gio()),
        }
    }
}

use std::future::Future as _;

impl AsyncRead for Socket {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        match Pin::new(&mut this.tcp).poll_read(cx, buf) {
            Poll::Ready(r) => {
                this.hen_doc = None;
                Poll::Ready(r)
            }
            Poll::Pending => {
                let khi = if this.dang_xu_ly.load(Ordering::SeqCst) > 0 {
                    KhiDenHan::GiaHan
                } else {
                    KhiDenHan::Bao
                };
                kiem_hen(&mut this.hen_doc, this.cho_doc_ghi, khi, cx).map(Err)
            }
        }
    }
}

impl AsyncWrite for Socket {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = &mut *self;
        match Pin::new(&mut this.tcp).poll_write(cx, buf) {
            Poll::Ready(r) => {
                // Ghi xong (thường là trả lời): lần đọc kế tiếp được chờ đủ thời gian.
                this.hen_ghi = None;
                this.hen_doc = None;
                Poll::Ready(r)
            }
            Poll::Pending => {
                kiem_hen(&mut this.hen_ghi, this.cho_doc_ghi, KhiDenHan::Bao, cx).map(Err)
            }
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        match Pin::new(&mut this.tcp).poll_flush(cx) {
            Poll::Ready(r) => {
                this.hen_ghi = None;
                Poll::Ready(r)
            }
            Poll::Pending => {
                kiem_hen(&mut this.hen_ghi, this.cho_doc_ghi, KhiDenHan::Bao, cx).map(Err)
            }
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.tcp).poll_shutdown(cx)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let this = &mut *self;
        match Pin::new(&mut this.tcp).poll_write_vectored(cx, bufs) {
            Poll::Ready(r) => {
                this.hen_ghi = None;
                this.hen_doc = None;
                Poll::Ready(r)
            }
            Poll::Pending => {
                kiem_hen(&mut this.hen_ghi, this.cho_doc_ghi, KhiDenHan::Bao, cx).map(Err)
            }
        }
    }

    fn is_write_vectored(&self) -> bool {
        self.tcp.is_write_vectored()
    }
}
