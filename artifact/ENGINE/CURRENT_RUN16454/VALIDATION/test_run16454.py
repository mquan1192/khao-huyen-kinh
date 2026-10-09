from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c32_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C32_HISTORICAL_CALENDAR_CLOSURE_V1.yaml').read_text())
def test_current_outcome_b(): assert m.qualify(eligible_page_packets=0,machine_rows=0,full_year_ready=0)=='OUTCOME_B_EXACT_EVIDENCE_BACKLOG_BLOCKED'
def test_outcome_a_requires_all_evidence(): assert m.qualify(eligible_page_packets=1,machine_rows=12,full_year_ready=1).startswith('OUTCOME_A_')
def test_no_conversion_claim_under_b(): assert not m.may_claim_conversion(d()['outcome'])
def test_exact_backlog_three_witnesses(): assert {x['witness'] for x in d()['exact_backlog']}=={'R2200','A.1237','VHv.2814'}
def test_empirical_unchanged(): assert m.empirical_state()=='NO_RELIABLE_BASIS_NO_REAL_DATASET' and d()['full_year_ready']==0
