import importlib.util,pathlib,pytest
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'scalar_models_g2.py';s=importlib.util.spec_from_file_location('s',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ar_short(): assert m.ar1_fit([1,2])['state']=='INSUFFICIENT_DATA'
def test_ar_trend(): assert m.ar1_fit([1,2,3,4])['forecast']>4
def test_ses(): assert m.ses_forecast([1,2,3],1)['forecast']==3
def test_ses_short(): assert m.ses_forecast([])['state']=='INSUFFICIENT_DATA'
def test_alpha():
 with pytest.raises(ValueError):m.ses_forecast([1],0)
