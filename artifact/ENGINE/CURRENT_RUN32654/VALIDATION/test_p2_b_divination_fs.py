import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'ORCHESTRATION'))
import operator_closure_p2 as P

def test_11_liuyao_missing_stage(): assert P.liuyao_event({})['state']=='MISSING_PALACE_STAGE'
def test_12_liuyao_invalid_stage(): assert P.liuyao_event({'palace_stage':99})['state']=='INVALID_PALACE_STAGE'
def test_13_liuyao_bounded(): assert P.liuyao_event({'palace_stage':1})['state']=='BOUNDED_EVENT_READING'
def test_14_liuyao_no_vote(): assert P.liuyao_event({'palace_stage':1})['majority_vote'] is False
def test_15_liuyao_no_merge(): assert P.liuyao_event({'palace_stage':1})['later_editorial_addition_auto_merged'] is False
def test_16_change_invalid(): assert P.liuyao_event({'palace_stage':1,'lines':[1,0],'moving_lines':[1]})['state']=='INVALID_HEXAGRAM'
def test_17_fushen_missing(): assert P.fushen({})['state']=='MISSING_USEFUL_KIN'
def test_18_fs_missing_family(): assert P.fengshui({})['state']=='MISSING_FAMILY'
def test_19_fs_sanhe_no_auto(): assert P.fengshui({'family':'SAN_HE','stem':'甲','branch':'子'})['auto_execute'] is False
def test_20_fs_xk_no_auto(): assert P.fengshui({'family':'XUAN_KONG','period':9})['auto_execute'] is False
