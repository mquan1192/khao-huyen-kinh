from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/calendar_evidence_gate_c31.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C31_CALENDAR_ACQUISITION_V1.yaml').read_text())
def pkt(bytes=False,tx=False): return {'repository':'X','shelfmark':'Y','page_bytes':bytes,'transcription':tx,'provenance':True,'year_coverage':'1849'}
def test_metadata_only_blocked(): assert m.qualify(pkt())=='BLOCKED_BY_TABLE'
def test_bytes_without_transcription_blocked(): assert m.qualify(pkt(True,False))=='BLOCKED_BY_TABLE'
def test_complete_packet_can_pass_gate(): assert m.qualify(pkt(True,True))=='TABLE_EVIDENCE_READY'
def test_registry_preserves_full_year_zero(): assert d()['full_year_ready']==0 and d()['outcome']=='BLOCKED_BY_TABLE'
def test_no_modern_fallback(): assert not m.may_use_modern_fallback(pkt()) and d()['fallback']=='FORBIDDEN'
