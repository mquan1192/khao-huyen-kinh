BRANCHES=list('子丑寅卯辰巳午未申酉戌亥');YANG_STEMS=set('甲丙戊庚壬');BAZHUAN_DAYS={'甲寅','庚申','丁未','己未','癸丑'}
STEM_COMBINE={'甲':'己','己':'甲','乙':'庚','庚':'乙','丙':'辛','辛':'丙','丁':'壬','壬':'丁','戊':'癸','癸':'戊'}
STEM_LODGE={'甲':'寅','乙':'辰','丙':'巳','戊':'巳','丁':'未','己':'未','庚':'申','辛':'戌','壬':'亥','癸':'丑'}
BIEZE_NAMED_DAYS={'戊辰','戊午','丙辰','辛未','辛丑','丁酉','辛酉'}
def shift(b,n): return BRANCHES[(BRANCHES.index(b)+n)%12]
def bazhuan_no_ke(day_stem,day_branch,day_upper,chen_yin_upper):
 day=day_stem+day_branch
 if day not in BAZHUAN_DAYS:return {'status':'BLOCKED_NOT_BAZHUAN_DAY'}
 if day=='癸丑':return {'status':'BLOCKED_BAZHUAN_DAY_EXPECTS_KE_PROFILE'}
 init=shift(day_upper,2) if day_stem in YANG_STEMS else shift(chen_yin_upper,-2)
 return {'status':'EXECUTABLE_PROFILE_SPECIFIC','three_transmissions':[init,day_upper,day_upper]}
def bieze(day_stem,day_branch,heaven_at,day_upper,*,profile,eligibility_confirmed=False):
 day=day_stem+day_branch
 if day not in BIEZE_NAMED_DAYS:return {'status':'BLOCKED_DAY_NOT_IN_BIEZE_NAMED_SET','day':day}
 if not eligibility_confirmed:return {'status':'BLOCKED_BIEZE_ELIGIBILITY_NOT_CONFIRMED','day':day}
 if profile=='LIUREN_DAQUAN_CUIYAN_BIEZE_V1':
  if day_stem in YANG_STEMS: init=heaven_at(STEM_LODGE[STEM_COMBINE[day_stem]]);path='YANG_STEM_COMBINE_UPPER'
  else: init=shift(day_branch,4);path='YIN_BRANCH_FORWARD_TRINE'
  return {'status':'EXECUTABLE_PROFILE_SPECIFIC','initial':init,'three_transmissions':[init,day_upper,day_upper],'path':path}
 if profile=='JINGYOU_BIEZE_WORDING_V1':
  if day_stem in YANG_STEMS:
   init=heaven_at(STEM_LODGE[STEM_COMBINE[day_stem]]);return {'status':'EXECUTABLE_PROFILE_SPECIFIC','initial':init,'three_transmissions':[init,day_upper,day_upper]}
  return {'status':'PARTIAL_PROFILE_SPLIT_YIN_WORDING_NOT_NORMALIZED','witness_wording':'支合上神本位所得之神'}
 return {'status':'BLOCKED_UNKNOWN_PROFILE'}
