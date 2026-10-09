from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/migration_contract.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_supported_lineage(): assert m.migrate(17654)['status']=='SIDE_BY_SIDE_UPGRADE_SUPPORTED'
def test_no_inplace(): assert m.migrate(17654)['in_place'] is False
def test_no_rewrite(): assert m.migrate(17654)['historical_state_rewritten'] is False
def test_unknown_source(): assert m.migrate(1)['status']=='UNSUPPORTED_SOURCE_LINEAGE'
def test_rollback_immutable(): assert m.rollback_strategy()=='RESTORE_IMMUTABLE_PREVIOUS_PACKAGE'
