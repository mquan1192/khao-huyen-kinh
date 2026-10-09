import sys,tempfile
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6104'/'PRODUCTION'));from persistence import *
def test_01_write():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'x.json',{'a':1});assert p.exists()
def test_02_read():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'x.json',{'a':1});assert read_json(p)=={'a':1}
def test_03_hash():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'x.json',{'a':1});assert len(file_sha256(p))==64
def test_04_stable():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'x.json',{'b':2,'a':1});h=file_sha256(p);atomic_write_json(p,{'a':1,'b':2});assert file_sha256(p)==h
def test_05_replace():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'x.json',{'a':1});atomic_write_json(p,{'a':2});assert read_json(p)['a']==2
def test_06_migrate(): assert migrate({'schema_version':'1.0'},'1.1')['schema_version']=='1.1'
def test_07_note(): assert 'migration_note' in migrate({'schema_version':'1.0'},'1.1')
def test_08_same(): assert migrate({'schema_version':'1.1','x':1},'1.1')['x']==1
def test_09_bad():
 try:migrate({'schema_version':'0.1'},'1.1')
 except ValueError:pass
 else:assert False
def test_10_registry(): assert ('1.0','1.1') in MIGRATIONS
def test_11_parent():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'a'/'b.json',{});assert p.parent.name=='a'
def test_12_json_unicode():
 with tempfile.TemporaryDirectory() as d:
  p=atomic_write_json(Path(d)/'x.json',{'x':'紫微'});assert read_json(p)['x']=='紫微'
