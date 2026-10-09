from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'DLR/composition_guard_c33.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C33_DLR_COMPOSITION_GUARD_V1.yaml').read_text())
def test_no_match(): assert m.compose([])['state']=='NO_MATCH'
def test_single_rule(): assert m.compose([{'name':'元首課','matched':True}])['state']=='SINGLE_RULE'
def test_overlap_without_source_precedence_blocks(): assert m.compose([{'name':'A','matched':True},{'name':'B','matched':True}])['state']=='MULTIPLE_MATCHES_PRECEDENCE_UNRESOLVED'
def test_explicit_precedence_can_order(): assert m.compose([{'name':'B','matched':True},{'name':'A','matched':True}],['A','B'])['labels']==['A','B']
def test_no_invented_vote(): assert not m.invent_precedence_allowed() and not m.majority_vote_allowed() and d()['majority_vote'] is False
