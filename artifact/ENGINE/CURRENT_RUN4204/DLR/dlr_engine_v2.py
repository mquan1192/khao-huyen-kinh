from __future__ import annotations
from dlr_four_lessons import DLRPlate, construct_features, three_transmissions_normal, BRANCH_ELEMENT, STEM_ELEMENT, CONTROLS, YANG_STEMS, YANG_BRANCHES


def _remote_candidates(day_stem, lessons):
    de=STEM_ELEMENT[day_stem]; shen_ke=[]; ri_ke=[]
    seen=set()
    for x in lessons:
        b=x['upper_branch']
        if b in seen: continue
        seen.add(b); e=BRANCH_ELEMENT[b]
        if (e,de) in CONTROLS: shen_ke.append(b)
        if (de,e) in CONTROLS: ri_ke.append(b)
    return shen_ke,ri_ke

def _polarity_pick(day_stem, branches):
    yang=day_stem in YANG_STEMS
    m=[b for b in branches if (b in YANG_BRANCHES)==yang]
    return m[0] if len(m)==1 else None

def route(day_stem:str, day_branch:str, month_general:str, hour_branch:str):
    f=construct_features(day_stem,day_branch,month_general,hour_branch)
    lessons=f['lessons']; special=f['plate_state']
    # Source-corrected order: special plate does not erase existing 克.
    lower=[x for x in lessons if x['relation']=='LOWER_KE_UPPER']
    upper=[x for x in lessons if x['relation']=='UPPER_KE_LOWER']
    preferred=lower if lower else upper
    if preferred:
        if len(preferred)==1:
            init=preferred[0]['upper_branch']; method='ZEIKE_DIRECT'
        else:
            candidates=[x['upper_branch'] for x in preferred]
            pick=_polarity_pick(day_stem,candidates)
            if pick: init=pick; method='BIYONG'
            else:
                return {'status':'BLOCKED_NEEDS_SHEHAI','method':'SHEHAI','special_plate':special,'features':f}
        tx=three_transmissions_normal(init,month_general,hour_branch) if special=='NORMAL' else None
        return {'status':'ROUTED_INITIAL_USE','method':method,'initial':init,'three_transmissions':tx,'special_plate':special,'features':f,
                'note':'Special-plate transmission rules must be applied separately when plate is FUYIN/FANYIN.' if special!='NORMAL' else None}
    # No direct 克: special states now become operative.
    if special in {'FUYIN','FANYIN'}:
        return {'status':'ROUTED_SPECIAL_NO_KE','method':special,'features':f}
    # Remote 克: 神克日 has precedence over 日克神.
    shen,ri=_remote_candidates(day_stem,lessons)
    cand=shen if shen else ri; method='YAOKE_SHEN_KE_RI' if shen else ('YAOKE_RI_KE_SHEN' if ri else None)
    if cand:
        init=cand[0] if len(cand)==1 else _polarity_pick(day_stem,cand)
        if init is None: return {'status':'BLOCKED_REMOTE_TIE','method':method,'candidates':cand,'features':f}
        return {'status':'ROUTED_INITIAL_USE','method':method,'initial':init,'three_transmissions':three_transmissions_normal(init,month_general,hour_branch),'features':f}
    unique_pairs={(x['lower_symbol'],x['upper_branch']) for x in lessons}
    if len(unique_pairs)<4:
        return {'status':'BIEZE_OR_BAZHUAN_PROFILE_REQUIRED','features':f,'unique_lesson_pairs':len(unique_pairs)}
    return {'status':'ROUTED_MAOXING','method':'MAOXING','day_polarity':'GANG' if day_stem in YANG_STEMS else 'ROU','features':f}
