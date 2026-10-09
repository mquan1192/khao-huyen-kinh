"""Safety/epistemic envelope for user-facing traditional Ziwei synthesis."""
from typing import Mapping,Any

def synthesize(*,structural:Mapping[str,Any],focus:Mapping[str,Any],timing:Mapping[str,Any]|None=None)->dict:
    sections=[]
    for s in structural.get('sections',[]):
        if s.get('status') not in {'UNRESOLVED_INTERPRETATION','BLOCKED'} and s.get('signals'):
            sections.append({'target':s['target'],'signals':list(s['signals'])})
    unresolved=[s['target'] for s in structural.get('sections',[]) if s.get('status')=='UNRESOLVED_INTERPRETATION']
    timing_status=(timing or {}).get('status','NOT_REQUESTED')
    return {
      'status':'PARTIAL' if unresolved else 'READY_BOUNDED',
      'focus':focus,
      'traditional_observations':sections,
      'bounded_grade':structural.get('bounded_grade'),
      'timing_status':timing_status,
      'unresolved':unresolved,
      'advice_contract':{
        'allowed':['traditional_attention_theme','timing_window_with_profile','countermeasure_intent_as_traditional_practice'],
        'forbidden':['guaranteed_future','guaranteed_wealth','guaranteed_health','causal_certainty'],
      },
      'epistemic_note':'Traditional interpretive output; not empirical proof or deterministic forecast.',
    }
