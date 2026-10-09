PROFILE='ZENSHAN_BUYI_MAIN_K3'

def locate(useful_kin:str,current_lines:list[dict],palace_pure_lines:list[dict]):
    if any(x.get('kin')==useful_kin for x in current_lines):
        return {'state':'USEFUL_GOD_VISIBLE','profile':PROFILE,'hidden':None}
    candidates=[x for x in palace_pure_lines if x.get('kin')==useful_kin]
    if not candidates: return {'state':'NOT_FOUND_IN_PALACE_PURE','profile':PROFILE}
    c=candidates[0]; pos=int(c['line']); flying=next((x for x in current_lines if int(x.get('line',0))==pos),None)
    if flying is None: return {'state':'MISSING_FLYING_LINE','profile':PROFILE}
    return {'state':'HIDDEN_SPIRIT_LOCATED','profile':PROFILE,'hidden':c,'flying':flying,'line':pos}

def viability(flags:dict):
    useful=[
      bool(flags.get('day_month_generate')), bool(flags.get('hidden_wang')),
      bool(flags.get('flying_generates_hidden')), bool(flags.get('moving_generates_hidden')),
      bool(flags.get('day_month_or_moving_breaks_flying')), bool(flags.get('flying_weak_broken_tombed'))]
    blocked=[
      bool(flags.get('hidden_weak_no_qi')), bool(flags.get('day_month_attacks_hidden')),
      bool(flags.get('strong_flying_controls_hidden')), bool(flags.get('hidden_tombed_exhausted')),
      bool(flags.get('hidden_weak_and_void_or_month_broken'))]
    if any(blocked): state='HIDDEN_SPIRIT_BLOCKED'
    elif any(useful): state='HIDDEN_SPIRIT_USABLE_SIGNAL'
    else: state='UNRESOLVED_HIDDEN_SPIRIT'
    return {'state':state,'profile':PROFILE,'useful_conditions':sum(useful),'blocking_conditions':sum(blocked),'auto_prediction':False}
