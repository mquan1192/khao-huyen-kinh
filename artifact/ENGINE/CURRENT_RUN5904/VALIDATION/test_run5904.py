import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5904'/'VALIDATION_ENGINE'))
from prospective_registry import *
def d(): return freeze_declaration(forecast_id='f',issued_at='2026-01-01T00:00:00Z',target_time='2026-01-02T00:00:00Z',method_fp='m',candidates=[(1,2)])
def test_01_freeze(): assert d()['status']=='PROSPECTIVE_FROZEN'
def test_02_hash(): assert len(d()['declaration_sha256'])==64
def test_03_stable(): assert d()['declaration_sha256']==d()['declaration_sha256']
def test_04_candidate(): assert d()['candidates']==[[1,2]]
def test_05_badtime():
 try:freeze_declaration(forecast_id='f',issued_at='2026-01-02',target_time='2026-01-01',method_fp='m',candidates=[])
 except ValueError:pass
 else:assert False
def test_06_attach(): assert attach_once(d(),(1,3),'2026-01-02T01:00:00Z')['status']=='PROSPECTIVE_EVALUATED'
def test_07_outcome(): assert attach_once(d(),(1,3),'2026-01-02T01:00:00Z')['outcome']==[1,3]
def test_08_early():
 try:attach_once(d(),(), '2026-01-01T12:00:00Z')
 except ValueError:pass
 else:assert False
def test_09_not_frozen():
 try:attach_once({'status':'X'},(), 'z')
 except ValueError:pass
 else:assert False
def test_10_preserve(): assert attach_once(d(),(), '2026-01-03T00:00:00Z')['declaration']['declaration_sha256']==d()['declaration_sha256']
def test_11_method(): assert d()['method_fp']=='m'
def test_12_target(): assert d()['target_time'].startswith('2026-01-02')
