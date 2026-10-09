import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'SEQUENCE'))
from dataset_freeze_v3 import *
def meta(k='SYNTHETIC'): return {'dataset_id':'fixture','provenance':'unit-test','chronology':'ordered','target_definition':'fixture-target','data_class':k}
def test_01_none(): assert freeze(meta(),[])['status'].startswith('BLOCKED')
def test_02_missing(): assert freeze({},[1])['status'].startswith('BLOCKED')
def test_03_synth(): assert freeze(meta(),[1])['status']=='FROZEN'
def test_04_notemp(): assert not empirical_ready(freeze(meta(),[1]))
def test_05_real(): assert empirical_ready(freeze(meta('REAL'),[1]))
def test_06_n(): assert freeze(meta(),[1,2])['n']==2
def test_07_hash(): assert len(freeze(meta(),[1])['sha256'])==64
def test_08_det(): assert freeze(meta(),[1])['sha256']==freeze(meta(),[1])['sha256']
def test_09_meta(): assert freeze(meta(),[1])['sha256']!=freeze(meta('REAL'),[1])['sha256']
def test_10_rows(): assert freeze(meta(),[1])['sha256']!=freeze(meta(),[2])['sha256']
def test_11_badkind(): assert freeze(meta('UNKNOWN'),[1])['status'].startswith('BLOCKED')
def test_12_req(): assert len(REQUIRED_META)==5
