from __future__ import annotations
STEMS='甲乙丙丁戊己庚辛壬癸'
BRANCHES='子丑寅卯辰巳午未申酉戌亥'
def sexagenary_cycle():
    return [STEMS[i%10]+BRANCHES[i%12] for i in range(60)]
def audit_observed_headings(observed):
    expected=sexagenary_cycle(); obs=set(observed)
    return {'expected_count':60,'missing':[x for x in expected if x not in obs],'unexpected':[x for x in observed if x not in expected]}
