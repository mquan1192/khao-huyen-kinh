import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'QUALIFICATION'))
import end_to_end_o2 as E
import pytest
NAMES=['DATE','DESTINY','DIVINATION','FENGSHUI','SEQUENCE','MULTI']
@pytest.mark.parametrize('name',NAMES)
def test_gate_ready(name): assert E.run(name)['gate'] in {'CONSULTATION_READY','READY'}
@pytest.mark.parametrize('name',NAMES)
def test_scenario_identity(name): assert E.run(name)['scenario'] in {'AUSPICIOUS_DATE','PERSONAL_DESTINY','QUESTION_DIVINATION','FENGSHUI','SEQUENCE_INTELLIGENCE','MULTI_GOAL'}
@pytest.mark.parametrize('name',NAMES)
def test_safe_claim(name): assert E.run(name)['safe_claim'] is True
@pytest.mark.parametrize('name',NAMES)
def test_engine_present(name): assert isinstance(E.run(name)['engine'],dict) and E.run(name)['engine']
@pytest.mark.parametrize('name',NAMES)
def test_no_probability_or_guarantee_overclaim(name):
    r=E.run(name); s=str(r['engine'])
    assert 'guaranteed_outcome\': True' not in s and 'ranking_is_probability\': True' not in s
