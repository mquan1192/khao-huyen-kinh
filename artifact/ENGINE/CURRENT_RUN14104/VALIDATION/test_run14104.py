from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/debt_gate_c25.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C25_CRITICAL_DEBT_REOPEN_V1.yaml').read_text(encoding='utf-8'))
def test_priority_calendar_first(): assert d()['priority_order'][0]=='Historical Vietnam Calendar'
def test_blocker_fail_closed(): assert m.can_downgrade('BLOCKED_BY_SOURCE') is False
def test_needs_both(): assert m.can_downgrade('X',True,False) is False
def test_complete_can_move(): assert m.can_downgrade('X',True,True) is True
def test_no_promotion(): assert d()['canonical_promotion'] is False
