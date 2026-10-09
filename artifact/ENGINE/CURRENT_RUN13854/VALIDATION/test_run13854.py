from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('g',R/'ORCHESTRATION/profile_authority_gate_v2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing_profile_blocks(): assert m.evaluate('XJBF_SANHE_MONTH12')['status']=='BLOCKED_UNNAMED_PROFILE'
def test_jurisdiction_conflict_blocks(): assert m.evaluate('VN_CAL_JURISDICTION',{'era':'E','jurisdiction':'J','witness':'W'},jurisdiction_match=False)['status']=='BLOCKED_JURISDICTION_CONFLICT'
def test_witness_conflict_blocks(): assert m.evaluate('FENGSHUI_FAMILY',{'family':'F','work_witness':'W','formula_profile':'P'},witness_match=False)['status']=='BLOCKED_WITNESS_CONFLICT'
def test_profile_conflict_blocks(): assert m.evaluate('DLR_SHEHAI',{'shehai_witness_profile':'P'},conflict=True)['status']=='BLOCKED_PROFILE_CONFLICT'
def test_clean_profile_routes(): assert m.evaluate('QIMEN_REGIME',{'regime':'R','solar_term_boundary_profile':'S'})['status']=='PROFILE_AUTHORITY_ISOLATED'
