from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/transcription_contract_c32.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C32_TABLE_TRANSCRIPTION_CONTRACT_V1.yaml').read_text())
def test_empty_packet_blocked(): assert m.stop_gate({})=='SKIPPED_BLOCKED_BY_TABLE_BYTES'
def test_metadata_not_enough(): assert not m.eligible({'witness_id':'R2200','repository':'NLV'})
def test_complete_packet_ready(): assert m.eligible({k:'x' for k in m.REQUIRED})
def test_no_imputation(): assert not m.may_impute_missing()
def test_registry_zero_eligible(): assert d()['eligible_packets']==0 and d()['imputation']=='FORBIDDEN'
