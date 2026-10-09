import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/balance_resolver_d2.py';s=importlib.util.spec_from_file_location('b',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def r():return m.TraditionalBalanceResolverD2()
def test_hai_upper():assert r().resolve(source_case_id='PING_HAI_XIANG_SHIDE_LIUHE')['balance_class']=='UPPER'
def test_shen_middle():assert r().resolve(source_case_id='PING_SHEN_XIANG_YUEHAI')['balance_class']=='MIDDLE'
def test_tianli_middle_second():assert r().resolve(source_case_id='PING_ZIWUMAOYOU_TIANLI_SISHEN')['balance_class']=='MIDDLE_SECOND'
def test_unknown_unresolved():assert r().resolve(source_case_id='X')['status']=='UNRESOLVED_BALANCE_CLASS'
def test_invalid_external_rejected():
 try:r().resolve(validated_balance_class='MAGIC')
 except ValueError:return
 assert False
