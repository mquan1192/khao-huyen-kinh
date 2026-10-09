import pathlib,yaml
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'J1_VOL32_HOUR_TABLE_TRANSCRIPTION.yaml'
D=yaml.safe_load(P.read_text())
def test_profile_partial(): assert D['claim_state']=='PARTIAL_TRANSCRIPTION_PROFILE'
def test_no_full_claim(): assert D['full_60_day_table_executable'] is False
def test_expected_60_days(): assert D['coverage']['expected_days']==60
def test_missing_renzi_preserved(): assert any(x.get('expected_day')=='壬子' and x['state']=='BLOCKED_TRANSCRIPTION_GAP' for x in D['known_transcription_issues'])
def test_jihai_variant_preserved(): assert any(x.get('expected_day')=='己亥' and x.get('observed_heading')=='巳亥日十二時' for x in D['known_transcription_issues'])
