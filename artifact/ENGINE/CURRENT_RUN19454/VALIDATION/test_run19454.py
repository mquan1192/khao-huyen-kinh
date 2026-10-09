from pathlib import Path
import importlib.util,json,yaml
R=Path(__file__).resolve().parents[1];A=R.parent;s=importlib.util.spec_from_file_location('m',R/'RELEASE/terminal_release.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_candidate_verified(): assert m.terminal_state(True,False)=='RELEASE_CANDIDATE_VERIFIED'
def test_admin_not_implied(): assert m.terminal_state(True,True)=='STANDALONE_RESEARCH_RELEASE_APPROVED' and m.canonical_promotion() is False
def test_next_unopened(): assert m.next_run_opened() is False
def test_replan_required(): assert m.continuation()=='REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def test_v1_manifest_honest():
 x=json.loads((A/'RELEASE/V1_0_0/RELEASE_MANIFEST.json').read_text());assert x['version']=='1.0.0' and x['predictive_claim'] is False and x['admin_approved'] is False
