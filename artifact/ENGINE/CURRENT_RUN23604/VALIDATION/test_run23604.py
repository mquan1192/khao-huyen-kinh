import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'spatial_envelope_f2.py';s=importlib.util.spec_from_file_location('e',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_blocked(): assert m.build({'state':'BLOCKED_INPUT'})['state']=='BLOCKED_SPATIAL_INPUT'
def test_ready_empty(): assert m.build({'state':'READY'})['state']=='SPATIAL_EVIDENCE_READY'
def test_diag_family(): assert m.build({'state':'READY'},{'x':1})['findings'][0]['family']=='BAT_TRACH'
def test_form_only_when_complete(): assert len(m.build({'state':'READY'},None,{'state':'INSUFFICIENT_SITE_OBSERVATION'})['findings'])==0
def test_no_cross_merge(): assert m.build({'state':'READY'})['cross_family_merge'] is False
