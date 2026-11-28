"""KB dự án (kb/khk/du-an/) phải khớp repo. Lệch thì chạy: python sources/tools/kb_dong_bo.py --write"""
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "sources" / "tools"))
import kb_dong_bo as K  # noqa: E402


def test_kb_in_sync_with_repo():
    assert K.diff(K.build()) == [], "KB lệch với repo. Chạy: python sources/tools/kb_dong_bo.py --write rồi commit kb/"


def test_build_is_deterministic():
    assert K.build() == K.build()


def test_every_skill_and_area_has_a_page():
    pages = K.build()
    for d in (ROOT / "skills").iterdir():
        if (d / "SKILL.md").is_file():
            assert f"modules/{d.name}.md" in pages
    for name in ("so-nguon", "doi-chieu-sach", "the-tri-thuc", "van-khan", "phong-thuy", "web-api", "tai-lieu"):
        assert f"modules/{name}.md" in pages


def test_pages_point_at_real_files():
    """Mọi đường dẫn ghi trong _sources.md phải có thật."""
    rows = [l.split("|")[1].strip().strip("`") for l in K.build()["_sources.md"].split("\n") if l.startswith("| `")]
    assert rows and all((ROOT / r).is_file() for r in rows)


def test_hand_pages_are_listed_and_untouched():
    idx = K.build()["INDEX.md"]
    assert "`notes.md`" in idx and "`topics/cap-nhat-kb.md`" in idx
    assert "notes.md" not in K.build() and not any(n.startswith("topics/") for n in K.build())


def test_version_format_and_changelog_tag():
    assert K.bump("2026.11.28").startswith("2026.11.28-")
    first = next(l for l in K.CHANGELOG.read_text(encoding="utf-8").split("\n") if l.startswith("- ["))
    assert first.startswith(f"- {K.TAG} ")


def test_index_never_reads_sealed_package():
    cfg = json.loads((ROOT / ".qkb" / "config.json").read_text(encoding="utf-8"))
    assert "artifact/**" in cfg["exclude_patterns"]
    assert not any(p.startswith("artifact") for p in cfg["knowledge_paths"] + cfg["source_paths"])
