import sys;from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'PRODUCTION'))
from lineage_store import *
def c():
 x=append_event((),'DATASET_SNAPSHOT',{'fp':'d'},at='2026-01-01T00:00:00Z');return append_event(x,'FORECAST_FREEZE',{'fp':'f'},at='2026-01-02T00:00:00Z')
def test_01_valid():assert validate_chain(c())
def test_02_len():assert len(c())==2
def test_03_genesis():assert append_event((),'X',{},at='t')[0]['prev_hash']==GENESIS
def test_04_seq():assert c()[1]['seq']==2
def test_05_link():assert c()[1]['prev_hash']==c()[0]['hash']
def test_06_root():assert lineage_root(c())==c()[-1]['hash']
def test_07_emptyroot():assert lineage_root(())==GENESIS
def test_08_projection():assert 'payload' not in audit_projection(c())[0]
def test_09_tamper():
 x=list(c());x[0]=dict(x[0]);x[0]['payload']={'fp':'x'};assert not validate_chain(x)
def test_10_reorder():assert not validate_chain(tuple(reversed(c())))
def test_11_required():
 try:append_event((),'X',{},at='');assert False
 except ValueError:pass
def test_12_hashstable():assert c()[0]['hash']==c()[0]['hash']
