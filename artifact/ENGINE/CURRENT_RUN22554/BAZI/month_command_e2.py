GOOD={'正官','正財','偏財','正印','偏印','食神'}
ADVERSE={'七殺','傷官','劫財','陽刃'}
def assess(month_ten_god, present=()):
    p=set(present); out={'profile':'ZIPING_MONTH_COMMAND_V1','month_ten_god':month_ten_god,'state':'REVIEW','signals':[]}
    if month_ten_god=='正官':
        if '傷官' in p: out['signals'].append('官逢傷: FAILURE_RISK')
        if p & {'正財','偏財','正印','偏印'}: out['signals'].append('官逢財印: FORMATION_SUPPORT')
    elif month_ten_god in {'正財','偏財'}:
        if '正官' in p: out['signals'].append('財生官: FORMATION_SUPPORT')
        if '食神' in p: out['signals'].append('財逢食生: FORMATION_SUPPORT')
        if '劫財' in p: out['signals'].append('財逢劫: FAILURE_RISK')
    elif month_ten_god=='食神':
        if '偏印' in p: out['signals'].append('食逢梟: FAILURE_RISK')
        if p & {'正財','偏財'}: out['signals'].append('食神生財: FORMATION_SUPPORT')
    elif month_ten_god=='七殺':
        if '食神' in p: out['signals'].append('煞逢食制: CONTROL_SUPPORT')
        if p & {'正財','偏財'} and '食神' not in p: out['signals'].append('煞逢財無制: FAILURE_RISK')
    else: out['signals'].append('PROFILE_REQUIRES_DETAILED_RULE_BODY')
    if any('FAILURE_RISK' in x for x in out['signals']) and any(('SUPPORT' in x) for x in out['signals']): out['state']='MIXED_REQUIRES_RESCUE_ANALYSIS'
    elif any('FAILURE_RISK' in x for x in out['signals']): out['state']='FAILURE_RISK'
    elif any('SUPPORT' in x for x in out['signals']): out['state']='FORMATION_SUPPORTED'
    return out
