"""Run8104: explicit discovery→freeze→holdout→prospective state machine."""
STAGES=('DISCOVERY','FROZEN','HOLDOUT_EVALUATED','PROSPECTIVE_REGISTERED','PROSPECTIVE_EVALUATED')
def freeze(h):
 if h.get('stage','DISCOVERY')!='DISCOVERY':raise ValueError('freeze only discovery')
 x=dict(h);x['stage']='FROZEN';x['frozen_rule']=dict(h.get('rule',{}));return x
def advance(h,target):
 if target not in STAGES:raise ValueError('bad target')
 order={s:i for i,s in enumerate(STAGES)};cur=h.get('stage','DISCOVERY')
 if order[target]!=order[cur]+1:raise ValueError('non-sequential transition')
 x=dict(h);x['stage']=target;return x
def may_use_for_candidate_boost(h):return h.get('stage') in ('HOLDOUT_EVALUATED','PROSPECTIVE_REGISTERED','PROSPECTIVE_EVALUATED') and h.get('holdout_pass') is True
