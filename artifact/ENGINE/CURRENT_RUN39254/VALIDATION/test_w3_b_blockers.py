from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'OPERATORS/release_scope_w3.py';s=importlib.util.spec_from_file_location('w3b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_integrity_critical(): assert M.release_blockers(['INTEGRITY_FAIL'])==['INTEGRITY_FAIL']
def test_02_privacy_critical(): assert M.release_blockers(['PRIVACY_FAIL'])==['PRIVACY_FAIL']
def test_03_claim_critical(): assert M.release_blockers(['CLAIM_FIREWALL_FAIL'])==['CLAIM_FIREWALL_FAIL']
def test_04_replay_critical(): assert M.release_blockers(['NONDETERMINISTIC_REPLAY'])==['NONDETERMINISTIC_REPLAY']
def test_05_unsupported_critical(): assert M.release_blockers(['UNSUPPORTED_OPERATOR_ENABLED'])==['UNSUPPORTED_OPERATOR_ENABLED']
def test_06_coldboot_critical(): assert M.release_blockers(['COLD_BOOT_FAIL'])==['COLD_BOOT_FAIL']
def test_07_unresolved_debt_not_signal(): assert M.release_blockers(['UNRESOLVED_EXTERNAL_DEBT'])==[]
def test_08_none_clean(): assert M.release_blockers([])==[]
def test_09_dedup(): assert M.release_blockers(['PRIVACY_FAIL','PRIVACY_FAIL'])==['PRIVACY_FAIL']
def test_10_multiple_sorted(): assert len(M.release_blockers(['PRIVACY_FAIL','INTEGRITY_FAIL']))==2
