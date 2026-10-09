BRANCHES=list('子丑寅卯辰巳午未申酉戌亥')
STEM_LODGE={'甲':'寅','乙':'辰','丙':'巳','戊':'巳','丁':'未','己':'未','庚':'申','辛':'戌','壬':'亥','癸':'丑'}
STEM_ELEMENT={'甲':'木','乙':'木','丙':'火','丁':'火','戊':'土','己':'土','庚':'金','辛':'金','壬':'水','癸':'水'}
BRANCH_ELEMENT={'亥':'水','子':'水','丑':'土','寅':'木','卯':'木','辰':'土','巳':'火','午':'火','未':'土','申':'金','酉':'金','戌':'土'}
CONTROLS={('木','土'),('土','水'),('水','火'),('火','金'),('金','木')};YANG_STEMS=set('甲丙戊庚壬');MENG=set('寅申巳亥');ZHONG=set('子午卯酉')
def earth_position(x): return STEM_LODGE.get(x,x)
def path_after_start_to_home(start,home):
 i=BRANCHES.index(start);out=[]
 for k in range(1,13):
  b=BRANCHES[(i+k)%12];out.append(b)
  if b==home:break
 return out
def depth_count(upper,lower,relation):
 ue=BRANCH_ELEMENT[upper];start=earth_position(lower);total=0;hits=[]
 for b in path_after_start_to_home(start,upper):
  elems=[('BRANCH:'+b,BRANCH_ELEMENT[b])]+[('STEM:'+s,STEM_ELEMENT[s]) for s,l in STEM_LODGE.items() if l==b]
  for label,e in elems:
   hit=((e,ue) in CONTROLS) if relation=='LOWER_KE_UPPER' else ((ue,e) in CONTROLS)
   if hit: total+=1;hits.append(label)
 return {'depth':total,'hits':hits,'upper':upper,'start':start}
def season_class(x):
 b=earth_position(x);return 'MENG' if b in MENG else ('ZHONG' if b in ZHONG else 'JI')
def resolve_equal_depth(candidates,day_stem,profile='JINGYOU_EQUAL_DEPTH_V1'):
 if not candidates:return None
 if profile=='LIUREN_DAQUAN_V7_MENG_ZHONG_JI_V1':
  for cls in ('MENG','ZHONG','JI'):
   c=[x for x in candidates if season_class(x['lower_symbol'])==cls]
   if len(c)==1:return c[0]
   if len(c)>1:candidates=c;break
 side='DAY' if day_stem in YANG_STEMS else 'CHEN';c=[x for x in candidates if x.get('lesson_side')==side]
 return c[0] if c else candidates[0]
