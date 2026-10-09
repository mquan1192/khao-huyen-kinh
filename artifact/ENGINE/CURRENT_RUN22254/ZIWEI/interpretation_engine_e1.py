"""Bounded Ziwei structural interpretation profile for V0.11.x-DEV."""
from __future__ import annotations
from dataclasses import dataclass
from typing import Mapping, Any

PROFILE_ID='ZIWEI_QUANSHU_TANXING_ORDER_E1_V1'
ORDER=('命宮','身主','三方','福德','family')

GRADE_RULES=(
 ('UPPER_UPPER',('ming_has_main_auspicious','ming_dignified','ming_transformed_auspicious','three_directions_auspicious')),
 ('UPPER_SECOND',('ming_no_main_but_auspicious','three_directions_auspicious')),
 ('MIDDLE',('ming_mixed_or_neutral','three_directions_medium')),
 ('BROKEN_BY_THREE_DIRECTIONS',('ming_main_dignified','three_directions_malefic')),
 ('LOWER',('ming_no_auspicious','ming_malefic_transformed_inauspicious','ming_fallen')),
)

@dataclass(frozen=True)
class InterpretationResult:
    value: Mapping[str,Any]
    profile_id: str=PROFILE_ID
    epistemic_class: str='TRADITIONAL_RULE'

def _tri_state(predicates: Mapping[str,Any], names: tuple[str,...]):
    vals=[]
    for n in names:
        if n not in predicates:return None
        vals.append(bool(predicates[n]))
    return all(vals)

def bounded_grade(predicates: Mapping[str,Any])->dict:
    # Positive matches only; missing predicates never become False evidence.
    for grade, req in GRADE_RULES:
        ok=_tri_state(predicates,req)
        if ok is True:
            return {'status':'RESOLVED_BOUNDED','grade':grade,'requires':list(req)}
    return {'status':'UNRESOLVED_INTERPRETATION','grade':None,
            'reason':'no complete source-bounded grade predicate set matched'}

def interpret_structural(signal_envelope: Mapping[str,Any])->InterpretationResult:
    sections=[]
    for target in ORDER:
        raw=signal_envelope.get(target)
        if raw is None:
            sections.append({'target':target,'status':'UNRESOLVED_INTERPRETATION','signals':[]})
        else:
            if isinstance(raw, Mapping):
                status=raw.get('status','PROVIDED')
                signals=list(raw.get('signals',[]))
                provenance=list(raw.get('provenance',[]))
            else:
                status='PROVIDED';signals=[raw];provenance=[]
            sections.append({'target':target,'status':status,'signals':signals,'provenance':provenance})
    grade=bounded_grade(signal_envelope.get('grade_predicates',{}))
    return InterpretationResult({
        'analysis_order':list(ORDER),
        'sections':sections,
        'bounded_grade':grade,
        'claim_scope':'TRADITIONAL_STRUCTURAL_INTERPRETATION_ONLY',
        'predictive_claim':False,
        'deterministic_life_claim':False,
    })
