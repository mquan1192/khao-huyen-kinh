import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'J2_CLOSURE_RUN27254.yaml').read_text())
def test_run(): assert D['run']==27254
def test_profile_partial(): assert D['state']=='PROFILE_SPECIFIC_PARTIAL'
def test_no_release_blocker(): assert D['release_blocker'] is False
def test_shortcut_rejected(): assert any('rejection' in x for x in D['implemented'])
def test_guardian_due(): assert D['guardian_next']=='CHECKPOINT_DUE'
