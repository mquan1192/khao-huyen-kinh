from __future__ import annotations
from dataclasses import dataclass

@dataclass(frozen=True)
class ClosureDecision:
    status:str
    reason:str
    model_mean:float|None
    baseline_mean:float|None
    win_fraction:float|None

def paired_evidence(model, baseline, *, min_margin=0.0, min_win_fraction=.6):
    if len(model)!=len(baseline) or not model:
        return ClosureDecision('NO_RELIABLE_BASIS','INSUFFICIENT_OR_UNPAIRED',None,None,None)
    diffs=[m-b for m,b in zip(model,baseline)]
    mm=sum(model)/len(model); bm=sum(baseline)/len(baseline); wins=sum(d>min_margin for d in diffs)/len(diffs)
    if mm-bm>min_margin and wins>=min_win_fraction:
        return ClosureDecision('EVIDENCE_SUPPORTED_EXPERIMENTALLY','PAIRED_WALKFORWARD_MARGIN',mm,bm,wins)
    return ClosureDecision('NO_RELIABLE_BASIS','FAILED_STABILITY_GATE',mm,bm,wins)

def p4_gate(*, forecast_frozen:bool, equal_budget_baseline:bool, chronology_safe:bool, evidence:ClosureDecision, probability_calibrated:bool=False):
    blockers=[]
    if not forecast_frozen: blockers.append('FORECAST_NOT_FROZEN_PRE_OUTCOME')
    if not equal_budget_baseline: blockers.append('BASELINE_NOT_EQUAL_BUDGET')
    if not chronology_safe: blockers.append('CHRONOLOGY_LEAKAGE_RISK')
    if blockers: return {'status':'BLOCKED','blockers':tuple(blockers),'claim_probability':False}
    return {'status':'P4_CLOSED_CANDIDATE','evidence_status':evidence.status,'claim_probability':bool(probability_calibrated and evidence.status=='EVIDENCE_SUPPORTED_EXPERIMENTALLY'),'blockers':()}
