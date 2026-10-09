from datetime import datetime
JU_TABLE={'冬至': ('YANG', 1, 7, 4), '小寒': ('YANG', 2, 8, 5), '大寒': ('YANG', 3, 9, 6), '立春': ('YANG', 8, 5, 2), '雨水': ('YANG', 9, 6, 3), '驚蟄': ('YANG', 1, 7, 4), '春分': ('YANG', 3, 9, 6), '清明': ('YANG', 4, 1, 7), '穀雨': ('YANG', 5, 2, 8), '立夏': ('YANG', 4, 1, 7), '小滿': ('YANG', 5, 2, 8), '芒種': ('YANG', 6, 3, 9), '夏至': ('YIN', 9, 3, 6), '小暑': ('YIN', 8, 2, 5), '大暑': ('YIN', 7, 1, 4), '立秋': ('YIN', 2, 5, 8), '處暑': ('YIN', 1, 4, 7), '白露': ('YIN', 9, 3, 6), '秋分': ('YIN', 7, 1, 4), '寒露': ('YIN', 6, 9, 3), '霜降': ('YIN', 5, 8, 2), '立冬': ('YIN', 6, 9, 3), '小雪': ('YIN', 5, 8, 2), '大雪': ('YIN', 4, 7, 1)}
UPPER=set('子午卯酉');MIDDLE=set('寅申巳亥');LOWER=set('辰戌丑未')
def _yuan(b): return 'UPPER' if b in UPPER else ('MIDDLE' if b in MIDDLE else ('LOWER' if b in LOWER else None))
def route(*,solar_term_name,solar_term_time,futou_time,futou_branch,profile='QIMEN_FAQIAO_CTEXT_V1'):
    if profile!='QIMEN_FAQIAO_CTEXT_V1':return {'status':'BLOCKED_UNKNOWN_PROFILE'}
    if not isinstance(solar_term_time,datetime) or not isinstance(futou_time,datetime):return {'status':'BLOCKED_NEEDS_EXACT_DATETIME'}
    row=JU_TABLE.get(solar_term_name); yuan=_yuan(futou_branch)
    if row is None or yuan is None:return {'status':'BLOCKED_INVALID_TERM_OR_FUTOU'}
    relation='正授' if futou_time==solar_term_time else ('超' if futou_time<solar_term_time else '接')
    idx={'UPPER':1,'MIDDLE':2,'LOWER':3}[yuan]
    return {'status':'EXECUTABLE_NAMED_PROFILE','profile':profile,'term':solar_term_name,'relation':relation,'yuan':yuan,'dun':row[0],'ju':row[idx], 'transition_note':'局 table resolved; interval split around 超/接 requires the named profile timing policy when asking for an instant between boundaries'}
