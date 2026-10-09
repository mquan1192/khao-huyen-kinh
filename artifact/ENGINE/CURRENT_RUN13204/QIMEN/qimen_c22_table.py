JU_TABLE={'冬至': ('YANG', 1, 7, 4), '小寒': ('YANG', 2, 8, 5), '大寒': ('YANG', 3, 9, 6), '立春': ('YANG', 8, 5, 2), '雨水': ('YANG', 9, 6, 3), '驚蟄': ('YANG', 1, 7, 4), '春分': ('YANG', 3, 9, 6), '清明': ('YANG', 4, 1, 7), '穀雨': ('YANG', 5, 2, 8), '立夏': ('YANG', 4, 1, 7), '小滿': ('YANG', 5, 2, 8), '芒種': ('YANG', 6, 3, 9), '夏至': ('YIN', 9, 3, 6), '小暑': ('YIN', 8, 2, 5), '大暑': ('YIN', 7, 1, 4), '立秋': ('YIN', 2, 5, 8), '處暑': ('YIN', 1, 4, 7), '白露': ('YIN', 9, 3, 6), '秋分': ('YIN', 7, 1, 4), '寒露': ('YIN', 6, 9, 3), '霜降': ('YIN', 5, 8, 2), '立冬': ('YIN', 6, 9, 3), '小雪': ('YIN', 5, 8, 2), '大雪': ('YIN', 4, 7, 1)}
UPPER=set('子午卯酉');MIDDLE=set('寅申巳亥');LOWER=set('辰戌丑未')
def yuan_from_futou_branch(b):
    if b in UPPER:return 'UPPER'
    if b in MIDDLE:return 'MIDDLE'
    if b in LOWER:return 'LOWER'
    return None
def ju(term,yuan):
    r=JU_TABLE.get(term)
    if r is None or yuan not in {'UPPER','MIDDLE','LOWER'}:return None
    idx={'UPPER':1,'MIDDLE':2,'LOWER':3}[yuan]
    return {'profile':'QIMEN_FAQIAO_CTEXT_V1','term':term,'dun':r[0],'yuan':yuan,'ju':r[idx]}
