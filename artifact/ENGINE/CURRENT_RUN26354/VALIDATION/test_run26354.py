import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'SCENARIOS'/'sequence_prediction_i2.py';s=importlib.util.spec_from_file_location('x',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_complete(): assert m.run()['state']=='SCENARIO_COMPLETE'
def test_no_signal(): assert m.run()['analysis']['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL'
def test_not_probability(): assert not m.run()['analysis']['ranking_is_probability']
def test_frozen(): assert m.run()['frozen_prediction'].get('status')=='FROZEN_BEFORE_OUTCOME'
def test_hash(): assert len(m.run()['dataset_hash'])==64
