import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'DLR'))
from shehai_profile import *
def test_01_case_ding_chou(): assert depth_count('丑','卯','LOWER_KE_UPPER')['depth']==1
def test_02_case_ding_hai(): assert depth_count('亥','丑','LOWER_KE_UPPER')['depth']==5
def test_03_case_geng_wu(): assert depth_count('午','庚','UPPER_KE_LOWER')['depth']==2
def test_04_case_geng_xu(): assert depth_count('戌','子','UPPER_KE_LOWER')['depth']==1
def test_05_stempos(): assert earth_position('庚')=='申'
def test_06_meng(): assert season_class('寅')=='MENG'
def test_07_zhong(): assert season_class('子')=='ZHONG'
def test_08_ji(): assert season_class('辰')=='JI'
def test_09_jingyou_yang(): assert resolve_equal_depth([{'lower_symbol':'寅','lesson_side':'DAY'},{'lower_symbol':'午','lesson_side':'CHEN'}],'甲')['lesson_side']=='DAY'
def test_10_jingyou_yin(): assert resolve_equal_depth([{'lower_symbol':'寅','lesson_side':'DAY'},{'lower_symbol':'午','lesson_side':'CHEN'}],'丁')['lesson_side']=='CHEN'
def test_11_daq_meng(): assert resolve_equal_depth([{'lower_symbol':'辰','lesson_side':'DAY'},{'lower_symbol':'寅','lesson_side':'CHEN'}],'甲','LIUREN_DAQUAN_V7_MENG_ZHONG_JI_V1')['lower_symbol']=='寅'
def test_12_path(): assert path_after_start_to_home('丑','亥')[-1]=='亥'
