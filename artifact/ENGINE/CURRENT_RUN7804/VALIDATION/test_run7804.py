import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN7804'/'SEQUENCE'))
from dataset_intelligence_v2 import *
def rows():return [{'timestamp':1,'sequence':[1,2]},{'timestamp':2,'sequence':[2,3]}]
def test_01_classes():assert len(CLASSES)==7
def test_02_ready():assert inspect(rows())['status']=='READY'
def test_03_unknown():assert inspect(rows())['process_class']=='UNKNOWN'
def test_04_declared():assert inspect(rows(),'CYCLIC')['process_class']=='CYCLIC'
def test_05_noinfer():assert inspect(rows())['classification_inferred'] is False
def test_06_empty():assert inspect([])['status']=='EMPTY'
def test_07_missing():assert inspect([{'sequence':[1]}])['missing_timestamp']==1
def test_08_dupe():assert inspect([{'timestamp':1,'sequence':[1]},{'timestamp':2,'sequence':[1]}])['duplicate_sequences']==1
def test_09_lengths():assert inspect([{'timestamp':1,'sequence':[1]},{'timestamp':2,'sequence':[1,2]}])['irregular_lengths']
def test_10_dist():assert inspect(rows())['length_distribution']=={2:2}
def test_11_baddecl():assert inspect(rows(),'MAGIC')['process_class']=='UNKNOWN'
def test_12_n():assert inspect(rows())['n']==2
