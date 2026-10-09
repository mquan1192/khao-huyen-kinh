from pathlib import Path
import importlib.util,yaml
ROOT=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('m',ROOT/'CURRENT_RUN12954/DLR/selected_ke_operators_v1.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def test_yuanshou_pos_neg(): assert m.yuanshou(upper_controls_lower_count=1,other_ke_count=0) and not m.yuanshou(upper_controls_lower_count=2,other_ke_count=0)
def test_guanjue_missing_input_semantics(): assert m.guanjue(yima_is_use=True,tiankui_in_transmissions=True,taichang_in_transmissions=True) and not m.guanjue(yima_is_use=True,tiankui_in_transmissions=False,taichang_in_transmissions=True)
def test_youzi_boundary(): assert m.youzi(transmissions=['辰','戌','丑'],xunding_is_use=True) and not m.youzi(transmissions=['辰','戌','寅'],xunding_is_use=True)
def test_yangjiu_disjunction(): assert m.yangjiu_classification(gan_or_zhi_rides_tomb=True)
def test_no_full64(): assert m.full_64_operator_ready() is False
