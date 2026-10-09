from __future__ import annotations
from dataclasses import dataclass

STEMS=list('甲乙丙丁戊己庚辛壬癸')
BRANCHES=list('子丑寅卯辰巳午未申酉戌亥')
STEM_LODGE={'甲':'寅','乙':'辰','丙':'巳','戊':'巳','丁':'未','己':'未','庚':'申','辛':'戌','壬':'亥','癸':'丑'}
STEM_ELEMENT={'甲':'木','乙':'木','丙':'火','丁':'火','戊':'土','己':'土','庚':'金','辛':'金','壬':'水','癸':'水'}
BRANCH_ELEMENT={'亥':'水','子':'水','丑':'土','寅':'木','卯':'木','辰':'土','巳':'火','午':'火','未':'土','申':'金','酉':'金','戌':'土'}
CONTROLS={('木','土'),('土','水'),('水','火'),('火','金'),('金','木')}
YANG_STEMS=set('甲丙戊庚壬'); YANG_BRANCHES=set('子寅辰午申戌')

@dataclass(frozen=True)
class Lesson:
    number:int
    lower_symbol:str
    lower_type:str
    upper_branch:str
    lower_element:str
    upper_element:str

class DLRPlate:
    """天盤/四課 construction profile.

    The four-lesson skeleton is attested in 景祐六壬神定經; the ten-stem lodging map
    is bound here to the transmitted 六壬指南 profile and is versioned explicitly.
    """
    def __init__(self, month_general:str, hour_branch:str):
        if month_general not in BRANCHES or hour_branch not in BRANCHES: raise ValueError('invalid branch')
        self.month_general=month_general; self.hour_branch=hour_branch
        self.offset=(BRANCHES.index(month_general)-BRANCHES.index(hour_branch))%12
    def heaven_at(self, earth_branch:str)->str:
        return BRANCHES[(BRANCHES.index(earth_branch)+self.offset)%12]
    @property
    def plate_state(self):
        if self.offset==0: return 'FUYIN'
        if self.offset==6: return 'FANYIN'
        return 'NORMAL'

    def four_lessons(self, day_stem:str, day_branch:str):
        if day_stem not in STEMS or day_branch not in BRANCHES: raise ValueError('invalid day ganzhi')
        lodge=STEM_LODGE[day_stem]
        u1=self.heaven_at(lodge); u2=self.heaven_at(u1)
        u3=self.heaven_at(day_branch); u4=self.heaven_at(u3)
        return [
            Lesson(1,day_stem,'STEM',u1,STEM_ELEMENT[day_stem],BRANCH_ELEMENT[u1]),
            Lesson(2,u1,'BRANCH',u2,BRANCH_ELEMENT[u1],BRANCH_ELEMENT[u2]),
            Lesson(3,day_branch,'BRANCH',u3,BRANCH_ELEMENT[day_branch],BRANCH_ELEMENT[u3]),
            Lesson(4,u3,'BRANCH',u4,BRANCH_ELEMENT[u3],BRANCH_ELEMENT[u4]),
        ]

def relation(lesson:Lesson):
    if (lesson.lower_element, lesson.upper_element) in CONTROLS: return 'LOWER_KE_UPPER'
    if (lesson.upper_element, lesson.lower_element) in CONTROLS: return 'UPPER_KE_LOWER'
    return 'NO_KE'

def biyong_matches(day_stem:str, lessons:list[Lesson], relation_type:str):
    yang_day=day_stem in YANG_STEMS
    c=[]
    for x in lessons:
        if relation(x)!=relation_type: continue
        upper_yang=x.upper_branch in YANG_BRANCHES
        if upper_yang==yang_day: c.append(x)
    return c

def construct_features(day_stem:str, day_branch:str, month_general:str, hour_branch:str):
    plate=DLRPlate(month_general,hour_branch)
    ls=plate.four_lessons(day_stem,day_branch)
    lower=[x for x in ls if relation(x)=='LOWER_KE_UPPER']
    upper=[x for x in ls if relation(x)=='UPPER_KE_LOWER']
    preferred=lower if lower else upper
    pref_type='LOWER_KE_UPPER' if lower else ('UPPER_KE_LOWER' if upper else None)
    biyong=biyong_matches(day_stem,preferred,pref_type) if pref_type else []
    return {
      'plate_state':plate.plate_state,
      'lessons':[x.__dict__|{'relation':relation(x)} for x in ls],
      'direct_lower_over_upper':len(lower),
      'direct_upper_over_lower':len(upper),
      'preferred_relation':pref_type,
      'biyong_candidate_lessons':[x.number for x in biyong],
      'biyong_unique':len(biyong)==1,
      'needs_shehai': bool(pref_type and len(preferred)>1 and len(biyong)!=1),
      'provenance_profile':'JINGYOU_FOUR_LESSON_SKELETON__LIUREN_ZHINAN_STEM_LODGING'
    }

def three_transmissions_normal(initial_branch:str, month_general:str, hour_branch:str):
    p=DLRPlate(month_general,hour_branch)
    mid=p.heaven_at(initial_branch); end=p.heaven_at(mid)
    return [initial_branch,mid,end]
