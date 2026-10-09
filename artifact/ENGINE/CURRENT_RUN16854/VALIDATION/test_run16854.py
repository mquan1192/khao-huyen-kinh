from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ZIWEI/aux_profile_router_c34.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_quanshu_taifu(): assert m.route('QUANSHU_WIKISOURCE','台輔')['start']=='午'
def test_quanshu_fenggao_forward(): assert m.route('QUANSHU_WIKISOURCE','封誥')['direction']=='FORWARD'
def test_unbound_doc_nonexec(): assert m.route('PRIOR_DOC_REVERSE_FROM_YIN','封誥')['executable'] is False
def test_no_universal(): assert m.universal_default() is None
def test_no_jielan_identity(): assert m.jielan_historical_identity_established() is False
