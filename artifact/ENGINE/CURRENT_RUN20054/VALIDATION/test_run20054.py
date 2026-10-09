from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
def load(rel,name):
 s=importlib.util.spec_from_file_location(name,R/rel);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
d=load('DLR/release_closure_v1.py','d');t=load('TAIYI/release_closure_v1.py','t')

def test_01_yuanshou_pos(): assert d.yuan_shou([1,0,0,0])['matched']
def test_02_yuanshou_neg_zero(): assert not d.yuan_shou([0,0,0,0])['matched']
def test_03_yuanshou_neg_multi(): assert not d.yuan_shou([1,1,0,0])['matched']
def test_04_guanjue_pos(): assert d.guan_jue(horse_initial=True,seals_in_transmissions=True)['matched']
def test_05_guanjue_subject_guard(): assert not d.guan_jue(horse_initial=True,seals_in_transmissions=True,relevant_to_subject=False)['matched']
def test_06_fugui_pos(): assert d.fu_gui(tianyi_initial=True,prosperous=True,touches_subject=True,transmissions_vital=True)['matched']
def test_07_fugui_missing(): assert not d.fu_gui(tianyi_initial=True,prosperous=True,touches_subject=False,transmissions_vital=True)['matched']
def test_08_xuangai_pos(): assert d.xuan_gai(initial='午',transmissions=['午','卯','子'])['matched']
def test_09_xuangai_wrong_initial(): assert not d.xuan_gai(initial='巳',transmissions=['午','卯','子'])['matched']
def test_10_zhuyin_pos(): assert d.zhu_yin(upper='戌',lower='巳',is_middle_transmission=True)['matched']
def test_11_zhuyin_boundary(): assert not d.zhu_yin(upper='戌',lower='巳',is_middle_transmission=False)['matched']
def test_12_zhuolun_geng(): assert d.zhuo_lun(lower='庚')['matched']
def test_13_zhuolun_you(): assert d.zhuo_lun(lower='酉')['matched']
def test_14_zhuolun_neg(): assert not d.zhuo_lun(lower='午')['matched']
def test_15_youzi_pos(): assert d.you_zi(transmissions=['辰','戌','未'],initial_has_xunding_or_tianma=True)['matched']
def test_16_youzi_non_earth(): assert not d.you_zi(transmissions=['辰','子','未'],initial_has_xunding_or_tianma=True)['matched']
def test_17_yangjiu_pos(): assert d.yang_jiu(recursive_control=True)['matched']
def test_18_universal_64_false(): assert d.universal_64ke_ready() is False
def test_19_universal_bifa_false(): assert d.universal_100bifa_ready() is False
def test_20_spirits_count(): assert len(t.SPIRITS_16)==16
def test_21_spirit_first(): assert t.spirit_for_slot(0)['spirit']=='地主'
def test_22_spirit_last(): assert t.spirit_for_slot(15)['spirit']=='大義'
def test_23_spirit_range_guard(): assert t.spirit_for_slot(16)['state']=='BLOCKED_OUT_OF_RANGE'
def test_24_stage_count(): assert len(t.eight_stage_order())==8
def test_25_five_generals_ready(): assert t.five_generals_gate(three_doors_ready=True,shiji_clear=True,wenchang_clear=True,host_guest_generals_clear=True)['ready']
def test_26_five_generals_block(): assert not t.five_generals_gate(three_doors_ready=False,shiji_clear=True,wenchang_clear=True,host_guest_generals_clear=True)['ready']
def test_27_place_10(): assert t.placement_digit(10)['digit']==1
def test_28_place_24(): assert t.placement_digit(24)['digit']==4
def test_29_place_fail_closed(): assert t.placement_digit(37)['state']=='BLOCKED_UNQUALIFIED_COUNT_RULE'
def test_30_registry_honest():
 x=yaml.safe_load((R/'REGISTRIES/LR_A_DLR_TAIYI_RELEASE_CLOSURE.yaml').read_text());assert x['dlr']['complete_64ke'] is False and x['taiyi']['full_engine'] is False
