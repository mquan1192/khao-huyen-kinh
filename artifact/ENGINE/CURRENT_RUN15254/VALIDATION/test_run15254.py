from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c28_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C28_QUALIFICATION_RUN15254.yaml').read_text())
def test_calendar_not_promotable(): assert not m.calendar_promotable(d())
def test_fail_closed(): assert m.fail_closed(d())
def test_full_year_zero(): assert d()['full_year_ready']==0
def test_no_canonical_promotion(): assert d()['canonical_promotion'] is False
def test_next(): assert d()['next_run']==15255
