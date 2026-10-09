from pathlib import Path
R=Path(__file__).resolve().parents[2]
def test_developer_guide(): assert 'Evidence chain' in (R/'RELEASE/DEVELOPER_GUIDE.md').read_text()
def test_rollback_immutable(): assert 'immutable' in (R/'RELEASE/ROLLBACK_GUIDE.md').read_text().lower()
def test_special_runner_documented(): assert 'CURRENT_RUN4304' in (R/'RELEASE/DEVELOPER_GUIDE.md').read_text()
def test_no_inplace_mutation():
 t=(R/'RELEASE/ROLLBACK_GUIDE.md').read_text().lower(); assert 'immutable' in t and 'new directory' in t
def test_admin_no_auto_promotion(): assert 'silently promoting canonical knowledge' in (R/'RELEASE/DEVELOPER_GUIDE.md').read_text()
