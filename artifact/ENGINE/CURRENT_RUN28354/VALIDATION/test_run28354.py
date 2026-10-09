from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'LIUYAO/fushen_k3.py';s=importlib.util.spec_from_file_location('k3fu',P);m=importlib.util.module_from_spec(s);sys.modules['k3fu']=m;s.loader.exec_module(m)
CUR=[{'line':1,'kin':'父母'},{'line':2,'kin':'兄弟'}]; PURE=[{'line':2,'kin':'妻財'}]
def test_visible(): assert m.locate('父母',CUR,PURE)['state']=='USEFUL_GOD_VISIBLE'
def test_hidden(): assert m.locate('妻財',CUR,PURE)['state']=='HIDDEN_SPIRIT_LOCATED'
def test_usable(): assert m.viability({'day_month_generate':True})['state']=='HIDDEN_SPIRIT_USABLE_SIGNAL'
def test_blocked_precedence(): assert m.viability({'day_month_generate':True,'strong_flying_controls_hidden':True})['state']=='HIDDEN_SPIRIT_BLOCKED'
def test_no_prediction(): assert m.viability({})['auto_prediction'] is False
