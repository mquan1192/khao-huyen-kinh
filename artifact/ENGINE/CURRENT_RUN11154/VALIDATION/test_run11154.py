import sys,pathlib,pytest
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'DLR'));import baifa_extraction_v2 as m

def test_1_vol11(): assert m.locator(1)['volume']==11
def test_50_vol11(): assert m.locator(50)['volume']==11
def test_51_vol12(): assert m.locator(51)['volume']==12
def test_100_vol12(): assert m.locator(100)['volume']==12
def test_title1(): assert m.locator(1)['title']=='前後引從升遷吉'
def test_title52(): assert m.locator(52)['title']=='罡塞鬼戶任謀為'
def test_untranscribed(): assert m.locator(30)['title_status']=='NOT_TRANSCRIBED_THIS_CYCLE'
def test_52_true(): assert m.selected_operator(52,{'chen_at_yin':1}) is True
def test_52_false(): assert m.selected_operator(52,{}) is False
def test_63(): assert m.selected_operator(63,{'gan_overcome_by_upper':1,'zhi_overcome_by_upper':1}) is True
def test_64(): assert m.selected_operator(64,{'gan_overcome_by_zhi_upper':1,'zhi_overcome_by_gan_upper':1}) is True
def test_range():
    with pytest.raises(ValueError):m.locator(101)
