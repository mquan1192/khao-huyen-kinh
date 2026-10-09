import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'FENGSHUI'/'spatial_input_f2.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing(): assert m.validate({})['state']=='BLOCKED_INPUT'
def test_ready(): assert m.validate({'sitting_bearing':0,'facing_bearing':180})['state']=='READY'
def test_bad_zone(): assert 'unsupported_zone_type' in m.validate({'sitting_bearing':0,'facing_bearing':180,'zones':[{'zone_type':'POOL','bearing':90}]})['errors']
def test_zone_bearing(): assert 'zone_bearing_missing' in m.validate({'sitting_bearing':0,'facing_bearing':180,'zones':[{'zone_type':'BED'}]})['errors']
def test_no_address_required(): assert 'address' not in m.validate({'sitting_bearing':0,'facing_bearing':180})['missing']
