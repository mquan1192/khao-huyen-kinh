import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'SCHEMAS'/'J1_HOUR_CELL_EVIDENCE_V1.yaml').read_text())
def test_schema_name(): assert D['schema']=='J1_HOUR_CELL_EVIDENCE_V1'
def test_source_lines_required(): assert 'source_lines' in D['required']
def test_states_include_block(): assert 'BLOCKED_TRANSCRIPTION_GAP' in D['allowed_states']
def test_no_silent_impute(): assert 'silent_imputation' in D['forbid']
def test_no_fake_full_fallback(): assert 'fallback_as_full_table' in D['forbid']
