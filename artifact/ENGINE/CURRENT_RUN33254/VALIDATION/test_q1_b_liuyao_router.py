from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load('q1ly_t',R/'CURRENT_RUN33254/ORCHESTRATION/liuyao_question_router_q1.py')

def test_01_missing_question(): assert M.route({})['state']=='MISSING_QUESTION'
def test_02_no_auto_useful_kin(): assert M.route({'question':'Q','question_type':'CAREER','request_useful_kin':True})['state']=='USEFUL_KIN_REQUIRED_NO_AUTO_INFERENCE'
def test_03_dynamic_route(): assert M.route({'question':'Q','palace_stage':1})['state']=='QUESTION_ROUTE_READY'
def test_04_changed_lines():
 o=M.route({'question':'Q','palace_stage':1,'lines':[0,0,0,0,0,0],'moving_lines':[2]}); assert o['outputs']['DYNAMIC_EVENT']['primary']['change']['changed'][1]==1
def test_05_fushen_requires_context(): assert M.route({'question':'Q','useful_kin':'父母'})['outputs']['FUSHEN']['state']=='MISSING_LINE_CONTEXT'
def test_06_fushen_visible():
 o=M.route({'question':'Q','useful_kin':'父母','current_lines':[{'line':1,'kin':'父母'}],'palace_pure_lines':[]}); assert o['outputs']['FUSHEN']['state']=='USEFUL_GOD_VISIBLE'
def test_07_combined_route():
 o=M.route({'question':'Q','palace_stage':1,'useful_kin':'父母','current_lines':[{'line':1,'kin':'父母'}],'palace_pure_lines':[]}); assert set(o['outputs'])=={'DYNAMIC_EVENT','FUSHEN'}
def test_08_invalid_stage_preserved(): assert M.route({'question':'Q','palace_stage':99})['outputs']['DYNAMIC_EVENT']['state']=='INVALID_PALACE_STAGE'
def test_09_question_redacted(): assert M.route({'question':'secret','palace_stage':1})['question_trace']=='[REDACTED]'
def test_10_claim_guards():
 o=M.route({'question':'Q','palace_stage':1}); assert o['majority_vote'] is False and o['auto_useful_kin_mapping'] is False and o['later_editorial_addition_auto_merged'] is False
