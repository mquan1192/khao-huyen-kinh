from __future__ import annotations
from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
DE_FACTORS={'天徳','月徳','天徳合','月徳合'}
class TraditionalAdjudicatorD2:
    def __init__(self):
        d=yaml.safe_load((ROOT/'CURRENT_RUN21604/REGISTRIES/D2_ADJUDICATION_MATRIX.yaml').read_text(encoding='utf-8'))
        self.levels={x['id']:x for x in d['six_levels']}
    def adjudicate(self, *, raw_state:str, matched_yi:list, matched_ji:list, active_factors:list,
                   balance_resolution:dict|None=None, de_still_ji:bool=False):
        has_de=bool(DE_FACTORS.intersection(active_factors))
        # Unmixed states can be published without pretending to infer a six-level mixed class.
        if raw_state in {'YI','DEFAULT_PERMISSIVE'} and not matched_ji:
            return {'status':'CLEAR_UNMIXED','publication':'YI_ONLY' if raw_state=='YI' else 'PERMISSIVE_NO_POSITIVE_CLAIM','has_de':has_de,'balance_class':None}
        if raw_state=='JI' and not matched_yi:
            return {'status':'CLEAR_UNMIXED','publication':'JI_ONLY','has_de':has_de,'balance_class':None}
        if raw_state=='NEITHER':
            return {'status':'CLEAR_UNMIXED','publication':'NO_ASSERTION','has_de':has_de,'balance_class':None}
        if raw_state!='BOTH': raise ValueError('unsupported raw_state')
        if not balance_resolution or not balance_resolution.get('balance_class'):
            return {'status':'UNRESOLVED_BALANCE_CLASS','publication':'NO_AUTO_PICK','has_de':has_de,'balance_class':None}
        bc=balance_resolution['balance_class']; level=self.levels[bc]
        publication=level['with_de' if has_de else 'without_de']
        if de_still_ji and publication=='YI_ONLY': publication='YI_WITH_RETAINED_SPECIAL_JI'
        return {'status':'TRADITIONAL_SIX_LEVEL_APPLIED','publication':publication,'has_de':has_de,'balance_class':bc,'source_description':level['description']}
