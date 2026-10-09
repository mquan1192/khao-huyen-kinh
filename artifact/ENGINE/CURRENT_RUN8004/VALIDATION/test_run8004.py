import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN8004'/'SEQUENCE'))
from candidate_generator_v2 import *
def test_01_uni():assert universe(4,2)==((1,2),(1,3),(1,4),(2,3),(2,4),(3,4))
def test_02_score():assert score_candidate((1,2),{1:1,2:2})==3
def test_03_rank():assert rank(((1,2),(3,4)),{3:5},1)==((3,4),)
def test_04_div():assert diversify(((1,2),(1,3),(3,4)),0)==((1,2),(3,4))
def test_05_size():assert generate(4,2,{},2)['candidate_space_size']==6
def test_06_top():assert len(generate(4,2,{},2)['top'])==2
def test_07_notprob():assert generate(4,2,{},2)['ranking_score_is_probability'] is False
def test_08_budget():assert generate(4,2,{},2)['baseline_budget']==2
def test_09_weight():assert generate(4,2,{4:10},1)['top'][0] in ((1,4),(2,4),(3,4))
def test_10_divgen():assert len(generate(4,2,{},6,0)['top'])<=2
def test_11_comb():assert len(universe(5,1))==5
def test_12_tuple():assert isinstance(generate(4,2,{},2)['top'],tuple)
