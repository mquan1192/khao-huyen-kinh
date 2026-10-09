from __future__ import annotations
from pathlib import Path
import yaml
from factor_engine_v2 import XJBFFactorEngineV2
HERE=Path(__file__).resolve().parent

class TrachNhatEngineV3:
    def __init__(self):
        self.doc=yaml.safe_load((HERE/'ACTION_RULES_V11_FULL_CANDIDATE.yaml').read_text(encoding='utf-8'))
        self.factor_engine=XJBFFactorEngineV2()
        self.by_action={}
        for r in self.doc['rules']:
            for a in r['actions']:
                if a in self.by_action: raise ValueError(f'duplicate action mapping {a}')
                self.by_action[a]=r

    def evaluate_factors(self, action:str, active_factors, *, lunar_day=None, context=None):
        context=context or {}; fs=set(active_factors); r=self.by_action.get(action)
        if not r: return {'status':'MISSING_RULE','action':action}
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
                    sel=c.get('selector'); hit=detail==c['applies_to'] and (sel is None or sel in fs)
                    if hit: ji.append(sel or 'SUBACTION_JI')
                    evaluated.append({'condition':c,'result':hit})
            else: unresolved.append(c)
        raw='BOTH' if yi and ji else ('YI' if yi else ('JI' if ji else 'NEITHER'))
        if r.get('default_policy')=='PERMISSIVE_EXCEPT_JI' and not ji: raw='DEFAULT_PERMISSIVE'
        return {'status':'PARTIAL_CONDITIONS' if unresolved else 'OK','action':action,'source_section':r['source_section'],
                'matched_yi':list(dict.fromkeys(yi)),'matched_ji':list(dict.fromkeys(ji)),'raw_state':raw,
                'unresolved_conditions':unresolved,'evaluated_conditions':evaluated,'default_policy':r.get('default_policy')}

    def evaluate_calendar_state(self, action:str, *, month_index:int, day_stem:str, day_branch:str, lunar_day=None, context=None, earth_ruling_after=False):
        f=self.factor_engine.generate(month_index=month_index,day_stem=day_stem,day_branch=day_branch,lunar_day=lunar_day,earth_ruling_after=earth_ruling_after)
        out=self.evaluate_factors(action,f['factors'],lunar_day=lunar_day,context=context)
        out['factor_state']=f
        out['pipeline_status']='PARTIAL_EXECUTABLE_V3'
        out['release_gate']='NOT_FULLY_EXECUTABLE' if (out['unresolved_conditions'] or f['warnings']) else 'RULE_EVALUATED_WITH_CURRENT_FACTOR_COVERAGE'
        out['coverage_warning']='54/129 factor labels remain unmaterialized; absence of an unmaterialized factor cannot be interpreted as factor absence.'
        return out

    def evaluate_resolved_modern_state(self, action:str, calendar_state:dict, *, lunar_day=None, context=None):
        if calendar_state.get('profile')!='MODERN_FIXED_QI_SWISSEPH_V1' and calendar_state.get('profile')!='MODERN_PROLEPTIC_GREGORIAN_FIXED_QI_V1':
            raise ValueError('calendar_state must be an explicitly supported modern fixed-qi profile')
        return self.evaluate_calendar_state(action,month_index=calendar_state['month_index'],day_stem=calendar_state['day_stem'],day_branch=calendar_state['day_branch'],lunar_day=lunar_day,context=context)
