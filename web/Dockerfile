# KHK web + API. Build từ thư mục gốc repo:
#   docker build -f web/Dockerfile -t khk-web .
#   docker run --rm -p 8787:8787 -e KHK_TOKEN=doi-ma-nay khk-web
FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    KHK_HOST=0.0.0.0 \
    KHK_PORT=8787

WORKDIR /khk
# pyyaml cho Sổ vận mệnh (đọc knowledge/cards.yaml); các môn khác chỉ cần thư viện chuẩn
RUN pip install --no-cache-dir pyyaml==6.0.2

COPY artifact/ artifact/
COPY skills/ skills/
COPY knowledge/ knowledge/
COPY sources/ sources/
COPY migration_tools/ migration_tools/
COPY web/ web/
COPY SOURCE_PROVENANCE.json REMOTE_SOURCE_PROFILE.json ./

# Kiểm checksum gói engine ngay lúc build; hỏng là dừng
RUN python migration_tools/verify_source.py | grep -q '"ok": true'

RUN useradd --system --no-create-home khk && chown -R khk /khk
USER khk
EXPOSE 8787
HEALTHCHECK --interval=60s --timeout=5s CMD python -c "import urllib.request;urllib.request.urlopen('http://127.0.0.1:8787/api/health',timeout=4)"
# Máy chủ từ chối khởi động nếu chưa đặt KHK_TOKEN; mở công khai thì đặt KHK_ALLOW_NO_TOKEN=1 (xem web/README.md)
CMD ["python", "web/server.py"]
