from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'LIUYAO/najia_six_spirits_k3.py';s=importlib.util.spec_from_file_location('k3nj',P);m=importlib.util.module_from_spec(s);sys.modules['k3nj']=m;s.loader.exec_module(m)
def test_qian(): assert [x['branch'] for x in m.construct('乾','乾')['lines']]==['子','寅','辰','午','申','戌']
def test_kun(): assert m.construct('坤','坤')['lines'][0]['branch']=='未'
def test_six_spirits_jia(): assert m.six_spirits('甲')['spirits'][0]=='青龍'
def test_six_spirits_ren(): assert m.six_spirits('壬')['spirits'][0]=='玄武'
def test_layer(): assert m.construct('乾','坤')['witness_layer']=='LATER_EDITORIAL_ADDITION'
