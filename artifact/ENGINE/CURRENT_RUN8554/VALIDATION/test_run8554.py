import sys;from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'PRODUCTION'))
from benchmark_package_v2 import *
def cases():return {k:{'expected':i} for i,k in enumerate(sorted(REQUIRED_CASES))}
def runner():return {'isolated_suite':True,'chronology_safe':True,'version':'2'}
def test_01_build():assert build_manifest(cases(),runner())['schema']=='2.0'
def test_02_cases():assert len(build_manifest(cases(),runner())['cases'])==5
def test_03_hash():assert len(manifest_hash(build_manifest(cases(),runner())))==64
def test_04_missing():
 x=cases();x.pop('null_random')
 try:build_manifest(x,runner());assert False
 except ValueError:pass
def test_05_runner():
 try:build_manifest(cases(),{'isolated_suite':False,'chronology_safe':True});assert False
 except ValueError:pass
def test_06_summarypass():assert result_summary([{'status':'PASS'}])['status']=='PASS'
def test_07_summaryfail():assert result_summary([{'status':'FAIL'}])['status']=='FAIL'
def test_08_emptyfail():assert result_summary([])['status']=='FAIL'
def test_09_counts():assert result_summary([{'status':'PASS'},{'status':'FAIL'}])['failed']==1
def test_10_expected():assert verify_expected_observable({'expected':3},3)
def test_11_wrong():assert not verify_expected_observable({'expected':3},4)
def test_12_change():
 x=cases();m1=build_manifest(x,runner());x['null_random']={'expected':99};assert manifest_hash(m1)!=manifest_hash(build_manifest(x,runner()))
