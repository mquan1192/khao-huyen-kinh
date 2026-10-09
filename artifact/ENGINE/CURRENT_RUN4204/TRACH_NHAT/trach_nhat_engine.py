from __future__ import annotations
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, Optional
import yaml

HERE = Path(__file__).resolve().parent

@dataclass
class ActionEvaluation:
    action: str
    matched_yi: list[str]
    matched_ji: list[str]
    raw_state: str
    adjudicated_state: str
    data_status: str
    notes: list[str]

class TrachNhatEngine:
    """Partial executable layer for the Xieji Bianfangshu profile.

    Input `active_factors` must be produced by a separate calendrical/factor engine.
    This module intentionally does not calculate stars/shensha from a Gregorian date.
    """
    def __init__(self):
        self.rules_doc = yaml.safe_load((HERE/'ACTION_RULES_CORE_V1.yaml').read_text(encoding='utf-8'))
        self.adj_doc = yaml.safe_load((HERE/'ADJUDICATION_XJBF_V10.yaml').read_text(encoding='utf-8'))
        self.rules = {r['source_label']:r for r in self.rules_doc['rules']}
        self.balance = {b['id']:b for b in self.adj_doc['balance_classes']}

    def evaluate(self, action: str, active_factors: Iterable[str], *, balance_class: Optional[str]=None, has_de: bool=False) -> ActionEvaluation:
        if action not in self.rules:
            return ActionEvaluation(action,[],[],'UNKNOWN','UNKNOWN','MISSING_RULE',['Action is not materialized in CORE_V1; no inference performed.'])
        factors=set(active_factors)
        r=self.rules[action]
        yi=[x for x in r['yi'] if x in factors]
        ji=[x for x in r['ji'] if x in factors]
        if yi and ji: raw='BOTH'
        elif yi: raw='YI'
        elif ji: raw='JI'
        else: raw='NEITHER'
        notes=[]
        if balance_class is None:
            adj='UNADJUDICATED'
            if raw=='BOTH': notes.append('Balance class required because both 宜 and 忌 factors are active.')
        else:
            if balance_class not in self.balance:
                raise ValueError(f'Unknown balance_class: {balance_class}')
            b=self.balance[balance_class]
            adj=b['with_de'] if has_de else b['without_de']
            notes.append('Adjudication class supplied externally; factor-strength classification is not computed by this module.')
        return ActionEvaluation(action,yi,ji,raw,adj,'OK',notes)

    def validate_invariants(self):
        # data-level sanity only
        assert len(self.rules)==19
        for k,r in self.rules.items():
            assert len(set(r['yi']))==len(r['yi'])
            assert len(set(r['ji']))==len(r['ji'])
        return True
