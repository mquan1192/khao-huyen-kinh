from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c30_terminal_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C30_TERMINAL_QUALIFICATION_RUN15854.yaml').read_text())
def cap():return yaml.safe_load((R/'REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN15854.yaml').read_text())
def test_terminal_candidate(): assert m.terminal_candidate(d())
def test_run15855_closed(): assert not m.can_open_next(d()) and d()['run15855_opened'] is False
def test_replan_required(): assert d()['continuation_after_verified_handoff']=='REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def test_empirical_unchanged(): assert cap()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET' and not m.empirical_promoted(d())
def test_xjbf_guard(): assert cap()['xjbf_candidate_rule_body_inventory']=='129/129' and cap()['xjbf_universal_operator_count_claim']=='NOT_CLAIMED'
