from __future__ import annotations
from pathlib import Path
import yaml

HERE=Path(__file__).resolve().parent
STEMS=list('甲乙丙丁戊己庚辛壬癸')
BRANCHES=list('子丑寅卯辰巳午未申酉戌亥')
TRIGRAM_BRANCH={'坤':'申','乾':'亥','艮':'寅','巽':'巳'}
MONTH_KEYS=['月破','月厭','月刑','月害','劫煞','災煞','月煞']
DE_KEYS=['天徳','天徳合','月徳','月徳合','月空']

class XJBFFactorEngine:
    """Partial factor generator from 協紀 month tables (Vols.20-31).

    Requires upstream resolution of the 協紀 solar-term month index. This module does
    not infer historical/local 節 timestamps; passing an integer month index asserts that
    upstream boundary resolution has already been done under the selected calendar profile.
    """
    def __init__(self):
        self.doc=yaml.safe_load((HERE/'MONTH_FACTOR_PROFILE_XJBF_V20_31.yaml').read_text(encoding='utf-8'))
        self.months={int(k):v for k,v in self.doc['months'].items()}
        self.jianchu=self.doc['jianchu_cycle']

    def _selector_matches(self, selector, day_stem, day_branch):
        if selector is None: return False
        selector=TRIGRAM_BRANCH.get(selector, selector)
        return selector==day_stem or selector==day_branch

    def generate(self, *, month_index:int, day_stem:str, day_branch:str, lunar_day:int|None=None):
        if month_index not in self.months: raise ValueError('month_index must be 1..12')
        if day_stem not in STEMS or day_branch not in BRANCHES: raise ValueError('invalid ganzhi component')
        m=self.months[month_index]
        factors=[]
        # monthly virtue/void selectors
        for k in DE_KEYS:
            if self._selector_matches(m.get(k), day_stem, day_branch): factors.append(k)
        # month building is identical to month branch; remaining monthly malign factors are explicit.
        if day_branch==m['month_branch']: factors.append('月建')
        for k in MONTH_KEYS:
            if day_branch==m[k]: factors.append(k)
        # 建除十二日: same branch as month branch is 建, then progress through branch cycle.
        offset=(BRANCHES.index(day_branch)-BRANCHES.index(m['month_branch']))%12
        factors.append(self.jianchu[offset])
        # exact stem/branch-day selectors used directly by Vol.11 action rules.
        factors.extend([f'{day_stem}日',f'{day_branch}日'])
        if lunar_day is not None:
            if not 1 <= lunar_day <= 30: raise ValueError('lunar_day must be 1..30')
            if lunar_day==1: factors.append('朔')
            if lunar_day==15: factors.extend(['十五日','望日'])
        # preserve deterministic order, no duplicates
        return {'status':'PARTIAL_FACTORS','month_index':month_index,'jie':m['jie'],'month_branch':m['month_branch'],'factors':list(dict.fromkeys(factors)),
                'coverage_note':'Only factors directly materialized from month-table headers/Jianchu/direct day selectors are generated; many 協紀 factors remain unresolved.'}
