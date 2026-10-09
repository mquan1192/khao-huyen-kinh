\
from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'DLR/evidence_operator_compiler_c26.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def full(): return {'title':'元首課','work':'六壬大全','witness':'C21','passage':'p','predicate':'exactly_one_upper_controls_lower','prerequisites':['四課'],'output':'元首','profile':'DLR_C21','fixture_passed':True}
def test_full_record_compiles(): assert m.compile_rule(full())['executable'] is True
def test_title_only_does_not_compile(): assert m.compile_rule(m.title_only('畢法第1'))['executable'] is False
def test_coverage_dimensions_separate():
    c=m.coverage([full(),m.title_only('畢法第1')]); assert c['title_indexed']==2 and c['predicate_formalized']==1 and c['executable']==1
def test_fixture_gate():
    x=full();x['fixture_passed']=False; assert m.compile_rule(x)['state']=='FIXTURE_REQUIRED'
def test_hard_guard_registry():
    d=yaml.safe_load((R/'REGISTRIES/C26_DLR_OPERATOR_COMPILER_V1.yaml').read_text(encoding='utf-8')); assert d['hard_guard']=='TITLE_INDEXED_NE_OPERATOR_EXECUTABLE'
