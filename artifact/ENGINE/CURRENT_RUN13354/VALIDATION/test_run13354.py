from pathlib import Path
import importlib.util,pytest
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'CURRENT_RUN13354/TAIYI/taiyi_arithmetic_trace_c22.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def test_zero(): assert m.residues(0)=={'r360':0,'r72':0,'r24':0,'three_quotient':0,'three_remainder':0}
def test_modular(): assert m.residues(361)['r360']==1 and m.ji_trace(421)['within_60']==1
def test_trace_profile(): assert m.taiyi_trace(100)['final_named_palace_status']=='PROFILE_COUNTING_LAYER_REQUIRED'
def test_negative_rejected():
 import pytest
 with pytest.raises(ValueError):m.residues(-1)
