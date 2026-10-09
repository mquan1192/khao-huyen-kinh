from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
s=importlib.util.spec_from_file_location('v1b',R/'CURRENT_RUN37754/SOURCE_EVIDENCE/primary_witness_v1.py');M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_jihai_blocked(): assert M.exact_glyph_gate('HEADING_JIHAI_SUSPECT')['verified'] is False
def test_02_renzi_blocked(): assert M.exact_glyph_gate('HEADING_RENZI_MISSING')['verified'] is False
def test_03_jihai_unresolved(): assert M.exact_glyph_gate('HEADING_JIHAI_SUSPECT')['resolved_value'] is None
def test_04_renzi_unresolved(): assert M.exact_glyph_gate('HEADING_RENZI_MISSING')['resolved_value'] is None
def test_05_no_auto_normalize_ji(): assert M.exact_glyph_gate('HEADING_JIHAI_SUSPECT')['auto_normalize'] is False
def test_06_no_auto_normalize_ren(): assert M.exact_glyph_gate('HEADING_RENZI_MISSING')['auto_normalize'] is False
def test_07_full_table_partial(): assert M.full_table_gate()['state']=='PARTIAL_SOURCE_TABLE_ONLY'
def test_08_full_not_exec(): assert M.full_table_gate()['full_operator_executable'] is False
def test_09_subset_exec(): assert M.full_table_gate()['bounded_subset_executable'] is True
def test_10_no_interpolation(): assert M.full_table_gate()['interpolation'] is False
