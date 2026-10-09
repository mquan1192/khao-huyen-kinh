import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6054'/'PRODUCTION'));from dataset_importer import *
def rows(): return [{'event_id':'1','timestamp':'2026-01-01T00:00:00+07:00','values':[1,2]},{'event_id':'2','timestamp':'2026-01-02T00:00:00+07:00','values':[2,3]}]
def test_01_import(): assert len(import_records(rows()))==2
def test_02_tuplevals(): assert import_records(rows())[0]['values']==(1,2)
def test_03_empty():
 try:import_records([])
 except ValueError:pass
 else:assert False
def test_04_dupid():
 x=rows();x[1]['event_id']='1'
 try:import_records(x)
 except ValueError:pass
 else:assert False
def test_05_naive():
 x=rows();x[0]['timestamp']='2026-01-01T00:00:00'
 try:import_records(x)
 except ValueError:pass
 else:assert False
def test_06_order():
 x=rows()[::-1]
 try:import_records(x)
 except ValueError:pass
 else:assert False
def test_07_emptyvals():
 x=rows();x[0]['values']=[]
 try:import_records(x)
 except ValueError:pass
 else:assert False
def test_08_dupvals():
 x=rows();x[0]['values']=[1,1]
 try:import_records(x)
 except ValueError:pass
 else:assert False
def test_09_allowdup():
 x=rows();x[0]['values']=[1,1];assert import_records(x,unique_values=False)[0]['values']==(1,1)
def test_10_snap(): assert dataset_snapshot(import_records(rows()),'fixture')['status']=='IMMUTABLE_SNAPSHOT'
def test_11_hash(): assert len(dataset_snapshot(import_records(rows()),'fixture')['sha256'])==64
def test_12_hashstable(): assert dataset_snapshot(import_records(rows()),'fixture')['sha256']==dataset_snapshot(import_records(rows()),'fixture')['sha256']
def test_13_hashsource(): assert dataset_snapshot(import_records(rows()),'a')['sha256']!=dataset_snapshot(import_records(rows()),'b')['sha256']
def test_14_source(): assert dataset_snapshot(import_records(rows()),'a')['source_ref']=='a'
