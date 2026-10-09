from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c36_terminal_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def cap():return yaml.safe_load((R/'REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN17654.yaml').read_text())
def test_run17655_unopened(): assert m.next_run_opened() is False
def test_replan_required(): assert m.continuation()=='REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def test_empirical_unchanged(): assert m.empirical_state()=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_candidate_not_predictive(): assert 'NOT_PREDICTIVE_PRODUCTION_ENGINE' in m.production_claim()
def test_xjbf_guard(): assert cap()['xjbf_candidate_rule_body_inventory']=='129/129' and cap()['xjbf_universal_operator_count_claim']=='NOT_CLAIMED'
