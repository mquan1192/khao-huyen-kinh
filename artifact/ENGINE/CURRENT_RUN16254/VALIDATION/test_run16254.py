from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/zero_row_extraction_c32.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C32_EXTRACTION_BATCH_V1.yaml').read_text())
def test_unchecked_empty_invalid(): assert m.extraction_batch(checked_sources=False,eligible_pages=0)['state']=='INVALID_UNCHECKED_EMPTY_BATCH'
def test_checked_zero_is_verified_zero(): assert m.extraction_batch(checked_sources=True,eligible_pages=0)=={'state':'VERIFIED_ZERO_ELIGIBLE_PAGES','rows':0}
def test_positive_pages_need_transcription(): assert m.extraction_batch(checked_sources=True,eligible_pages=2)['state']=='TRANSCRIPTION_REQUIRED'
def test_full_year_not_ready_zero(): assert not m.can_call_full_year_ready(0)
def test_no_synthetic_rows(): assert not m.synthetic_rows_allowed() and d()['machine_rows']==0
