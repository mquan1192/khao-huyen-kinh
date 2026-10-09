from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]; s=importlib.util.spec_from_file_location('m',R/'ZIWEI/jielan_evidence_gate_c34.py'); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
def test_missing_bytes_blocks(): assert m.gate({'work':'新刻纂集紫微斗數捷覽'})['operator_promotion'] is False
def test_hash_required(): assert 'page_bytes_sha256' in m.gate({'work':'新刻纂集紫微斗數捷覽'})['missing']
def test_wrong_work_blocks():
 r={k:'x' for k in m.REQUIRED}; r['work']='other'; assert m.gate(r)['status']=='PROFILE_MISMATCH'
def test_complete_record_collation_only():
 r={k:'x' for k in m.REQUIRED}; r['work']='新刻纂集紫微斗數捷覽'; assert m.gate(r)['status']=='PRIMARY_PASSAGE_ELIGIBLE_FOR_COLLATION'
def test_current_state_access_restricted(): assert m.current_jielan_state()=='SOURCE_LOCATED_ACCESS_RESTRICTED'
