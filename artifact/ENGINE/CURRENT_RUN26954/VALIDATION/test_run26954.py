import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'J1_CLOSURE_RUN26954.yaml').read_text())
def test_run(): assert D['run']==26954
def test_partial_state(): assert D['state']=='PARTIAL_TRANSCRIPTION_PROFILE'
def test_no_full(): assert D['full_60_day_hour_table_executable'] is False
def test_precise_coverage(): assert D['coverage']=={'verified_complete_days':4,'verified_cells':48,'expected_days':60,'expected_cells':720}
def test_checkpoint_due(): assert D['guardian_next']=='CHECKPOINT_DUE'
