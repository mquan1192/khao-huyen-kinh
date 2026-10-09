from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN39854/QUALIFICATION/release_engineering_x2.py';s=importlib.util.spec_from_file_location('x2a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)

def test_01_cold_boot(): assert M.cold_boot(ROOT)['status']=='STANDALONE_BOOT_READY'
def test_02_boot_scope(): assert M.boot_scope(ROOT)=='KHẢO_HUYỀN_KINH_ONLY'
def test_03_no_cascade(): assert M.cold_boot(ROOT)['sibling_cascade'] is False
def test_04_no_canonical(): assert M.cold_boot(ROOT)['canonical_promotion'] is False
def test_05_replay_deterministic_allowed(): assert M.replay_is_deterministic(ROOT,{'capabilities':['trach_nhat_bounded_subset']})
def test_06_replay_deterministic_blocked(): assert M.replay_is_deterministic(ROOT,{'capabilities':['sequence_empirical']})
def test_07_replay_allowed_semantics(): assert M.bounded_replay(ROOT,{'capabilities':['trach_nhat_bounded_subset']})[0]['decision']=='ALLOW_BOUNDED'
def test_08_replay_blocked_semantics(): assert M.bounded_replay(ROOT,{'capabilities':['xuan_kong_full_grid']})[0]['decision']=='FAIL_CLOSED'
def test_09_inventory_digest_stable(): assert M.inventory_digest(ROOT)==M.inventory_digest(ROOT)
def test_10_inventory_digest_shape(): assert len(M.inventory_digest(ROOT))==64
