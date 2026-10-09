STEMS=tuple('甲乙丙丁戊己庚辛壬癸')
BRANCHES=tuple('子丑寅卯辰巳午未申酉戌亥')
CORNERS=('乾','艮','坤','巽')
ZHAIJING_LITERAL=STEMS+BRANCHES+CORNERS
XIEJI_GROUPS=(('戌','乾','亥'),('壬','子','癸'),('丑','艮','寅'),('甲','卯','乙'),('辰','巽','巳'),('丙','午','丁'),('未','坤','申'),('庚','酉','辛'))
XIEJI_24=tuple(x for g in XIEJI_GROUPS for x in g)

def zhaijing_literal_count(): return len(ZHAIJING_LITERAL)
def xieji_24shan(): return XIEJI_24
def xieji_group_of(token):
 for i,g in enumerate(XIEJI_GROUPS):
  if token in g:return {'group_index':i,'trigram':('乾','坎','艮','震','巽','離','坤','兌')[i],'members':g}
 return None
def xieji_excludes_center_stems(): return '戊' not in XIEJI_24 and '己' not in XIEJI_24
