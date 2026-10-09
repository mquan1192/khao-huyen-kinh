from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]; s=importlib.util.spec_from_file_location('m',R/'EVIDENCE/acquisition_gate_c31.py'); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
def d(): return yaml.safe_load((R/'REGISTRIES/C31_ACQUISITION_PRIORITY_V1.yaml').read_text())
def test_calendar_metadata_not_operator(): assert not m.may_formalize(status='METADATA_ONLY',passage=True,provenance=True)
def test_access_locator_not_operator(): assert m.evidence_grade('LOCATED_ACCESS_RESTRICTED')=='LOCATOR_ONLY' and not m.may_formalize(status='LOCATED_ACCESS_RESTRICTED',passage=True,provenance=True)
def test_direct_text_requires_passage_and_provenance(): assert m.may_formalize(status='ACQUIRED_TEXT_WITNESS',passage=True,provenance=True) and not m.may_formalize(status='ACQUIRED_TEXT_WITNESS',passage=False,provenance=True)
def test_priority_contains_dlr_taiyi(): assert {x['domain'] for x in d()['priority']} >= {'DLR_LIUREN_DAQUAN','TAIYI_JINJING_SHIJING'}
def test_empirical_unchanged(): assert not m.empirical_promoted()
