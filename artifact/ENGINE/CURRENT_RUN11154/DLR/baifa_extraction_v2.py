VOL11=range(1,51); VOL12=range(51,101)
VERIFIED_TITLES={
1:'前後引從升遷吉',2:'首尾相見始終宜',3:'簾幕貴人高甲第',4:'催官使者赴官期',5:'六陽數足須公用',6:'六陰相繼盡昏迷',
17:'進茹空亡宜退步',18:'踏腳空亡進用宜',19:'胎財生氣妻懷孕',20:'胎財死氣損胎推',
51:'魁度天門關隔定',52:'罡塞鬼戶任謀為',53:'兩蛇夾墓凶難免',54:'虎視逢虎力難施',55:'所謀多拙逢羅網',56:'天網自裹己招非',57:'費有餘而得不足',58:'用破身心無所歸',59:'華蓋覆日人昏晦',60:'太陽射宅屋光輝',61:'干乘墓虎無占病',62:'支乘墓虎有伏屍',63:'彼此全傷防兩損',64:'夫婦蕪淫各有私',65:'干墓並關人宅廢',66:'支墳財並旅程稽',67:'受虎克神為病證',
93:'妄用三傳災福異',94:'喜懼空亡乃妙機',95:'六爻現卦防其克',96:'旬內空亡逐類推',97:'所筮不入仍憑類',98:'非占現類勿言之',99:'常問不應逢吉象',100:'已災凶逃返無疑'}
def locator(n):
    if not isinstance(n,int) or not 1<=n<=100: raise ValueError('method must be 1..100')
    return {'work':'六壬大全','volume':11 if n<=50 else 12,'method_number':n,'title':VERIFIED_TITLES.get(n),'title_status':'VERIFIED' if n in VERIFIED_TITLES else 'NOT_TRANSCRIBED_THIS_CYCLE'}
def selected_operator(n,ctx):
    if n==52:return bool(ctx.get('chen_at_yin'))
    if n==63:return bool(ctx.get('gan_overcome_by_upper') and ctx.get('zhi_overcome_by_upper'))
    if n==64:return bool(ctx.get('gan_overcome_by_zhi_upper') and ctx.get('zhi_overcome_by_gan_upper'))
    return None
def full_100_operator_ready():return False
