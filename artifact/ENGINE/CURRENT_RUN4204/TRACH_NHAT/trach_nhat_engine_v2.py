from __future__ import annotations
from pathlib import Path
import yaml
from factor_engine import XJBFFactorEngine

HERE=Path(__file__).resolve().parent

class TrachNhatEngineV2:
    def __init__(self):
        self.doc=yaml.safe_load((HERE/'ACTION_RULES_V11_FULL_CANDIDATE.yaml').read_text(encoding='utf-8'))
        self.factor_engine=XJBFFactorEngine()
        self.by_action={}
        for r in self.doc['rules']:
            for a in r['actions']:
                if a in self.by_action: raise ValueError(f'duplicate action mapping {a}')
                self.by_action[a]=r

    def evaluate_factors(self, action:str, active_factors, *, lunar_day=None, context=None):
        context=context or {}; fs=set(active_factors)
        r=self.by_action.get(action)
        if not r:
            return {'status':'MISSING_RULE','action':action}
        yi=[x for x in r['yi'] if x in fs]; ji=[x for x in r['ji'] if x in fs]
        evaluated=[]; unresolved=[]
        for c in r.get('conditions',[]):
            t=c['type']
            if t=='LUNAR_DAY_JI':
                if lunar_day is None: unresolved.append(c)
                elif lunar_day in c['days']: ji.append(f'LUNAR_DAY_{lunar_day}')
                evaluated.append({'condition':c,'result':lunar_day in c['days'] if lunar_day else None})
            elif t=='SUBACTION_JI':
                detail=context.get('subaction')
                if not detail: unresolved.append(c)
                else:
                    sel=c.get('selector')
                    if detail==c['applies_to'] and (sel is None or sel in fs): ji.append(sel or 'SUBACTION_JI')
                    evaluated.append({'condition':c,'result':detail==c['applies_to'] and (sel is None or sel in fs)})
            elif t in {'COMPOUND_YI','YI_INHERITANCE_CANDIDATE','SOLAR_TERM_WINDOW_YI','ACTION_SPECIFIC_YI'}:
                unresolved.append(c)
            else: unresolved.append(c)
        if yi and ji: raw='BOTH'
        elif yi: raw='YI'
        elif ji: raw='JI'
        else: raw='NEITHER'
        status='PARTIAL_CONDITIONS' if unresolved else 'OK'
        if r.get('default_policy')=='PERMISSIVE_EXCEPT_JI' and not ji:
            raw='DEFAULT_PERMISSIVE'
        return {'status':status,'action':action,'source_section':r['source_section'],'matched_yi':list(dict.fromkeys(yi)),'matched_ji':list(dict.fromkeys(ji)),'raw_state':raw,'unresolved_conditions':unresolved,'evaluated_conditions':evaluated,'default_policy':r.get('default_policy')}

    def evaluate_calendar_state(self, action:str, *, month_index:int, day_stem:str, day_branch:str, lunar_day=None, context=None):
        f=self.factor_engine.generate(month_index=month_index,day_stem=day_stem,day_branch=day_branch,lunar_day=lunar_day)
        out=self.evaluate_factors(action,f['factors'],lunar_day=lunar_day,context=context)
        out['factor_state']=f
        out['pipeline_status']='PARTIAL_END_TO_END'
        return out
