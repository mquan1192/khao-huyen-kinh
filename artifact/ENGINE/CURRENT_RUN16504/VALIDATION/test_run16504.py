from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'DLR/ke_predicates_c33.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C33_DLR_SELECTED_64KE_OPERATORS_V1.yaml').read_text())
def test_yuanshou_exactly_one(): assert m.yuan_shou(upper_controls_lower=[1,0,0,0])['matched'] and not m.yuan_shou(upper_controls_lower=[1,1,0,0])['matched']
def test_guanjue_two_source_paths(): assert m.guan_jue(horse_in_initial=True,seal_in_transmissions=True)['matched'] and m.guan_jue(seal_in_initial=True,horse_in_transmissions=True)['matched']
def test_guanjue_subject_relevance_guard(): assert not m.guan_jue(horse_in_initial=True,seal_in_transmissions=True,relevant_to_subject=False)['matched']
def test_yangjiu_any_named_path(): assert m.yang_jiu(stem_branch_on_tomb=True)['matched'] and not m.yang_jiu()['matched']
def test_not_full_64ke(): assert not m.universal_64ke_ready() and d()['64ke_full'] is False
