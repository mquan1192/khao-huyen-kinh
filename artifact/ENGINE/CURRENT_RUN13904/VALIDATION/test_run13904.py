from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('g',R/'ORCHESTRATION/failure_morphology_v2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_wrong_profile_blocks(): assert m.strong_output_allowed('WRONG_PROFILE') is False
def test_double_vote_dedup(): assert m.diagnose('DEPENDENT_METHOD_DOUBLE_VOTE')['action']=='DEDUP_OR_BLOCK_AGGREGATION'
def test_incomplete_source_partial(): assert m.diagnose('INCOMPLETE_SOURCE')['action']=='PRESERVE_PARTIAL'
def test_ambiguous_rule_blocks_operator(): assert m.strong_output_allowed('AMBIGUOUS_RULE') is False
def test_boundary_error_blocks(): assert m.diagnose('BOUNDARY_ERROR')['action']=='BLOCK_EXECUTION'
