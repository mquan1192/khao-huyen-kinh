from __future__ import annotations
from pathlib import Path
import yaml

HERE=Path(__file__).resolve().parent
STEMS=list('甲乙丙丁戊己庚辛壬癸')
BRANCHES=list('子丑寅卯辰巳午未申酉戌亥')
SEASON_BY_MONTH={1:'spring',2:'spring',3:'spring',4:'summer',5:'summer',6:'summer',7:'autumn',8:'autumn',9:'autumn',10:'winter',11:'winter',12:'winter'}

class XJBFFactorEngineV2:
    """Traditional-rule factor generator bound to 協紀辨方書 editorial profile.

    This engine does not claim empirical validity. It expects a month_index already
    resolved by an explicit calendar/solar-term profile. Historical and modern
    month-boundary profiles must not be silently interchanged.
    """
    def __init__(self):
        from factor_engine import XJBFFactorEngine
        self.base=XJBFFactorEngine()
        self.formulas=yaml.safe_load((HERE/'FACTOR_FORMULAS_XJBF_V3.yaml').read_text(encoding='utf-8'))
        self.records={r['factor']:r for r in self.formulas['factors']}

    def _match(self, rec, *, month_index, season, day_stem, day_branch, day_ganzhi, earth_ruling_after=False):
        t=rec['rule_type']; rule=rec['rule']
        if t=='MONTH_GANZHI_LOOKUP': return day_ganzhi==str(rule[month_index])
        if t=='MONTH_GANZHI_SET': return day_ganzhi in rule[month_index]
        if t=='MONTH_STEM_LOOKUP': return day_stem==str(rule[month_index])
        if t=='MONTH_STEM_SET': return day_stem in rule[month_index]
        if t=='MONTH_BRANCH_LOOKUP': return day_branch==str(rule[month_index])
        if t=='SEASON_STEM_SET': return day_stem in rule[season]
        if t=='SEASON_BRANCH_SET':
            if rec['factor']=='母倉' and earth_ruling_after and day_branch in ['巳','午']:
                return True
            return day_branch in rule[season]
        if t=='SEASON_GANZHI_SET': return day_ganzhi in rule[season]
        if t=='SEXAGENARY_SET': return day_ganzhi in rule
        if t=='DAY_BRANCH_SET': return day_branch in rule
        if t=='MONTH_TRIAD_OTHER_BRANCHES':
            month_branch=self.base.months[month_index]['month_branch']
            for triad in rule['triads']:
                if month_branch in triad:
                    return day_branch in [b for b in triad if b!=month_branch]
            return False
        raise ValueError(f'unsupported rule_type: {t}')

    def generate(self, *, month_index:int, day_stem:str, day_branch:str, lunar_day:int|None=None,
                 earth_ruling_after:bool=False):
        base=self.base.generate(month_index=month_index,day_stem=day_stem,day_branch=day_branch,lunar_day=lunar_day)
        season=SEASON_BY_MONTH[month_index]
        day_ganzhi=day_stem+day_branch
        factors=list(base['factors'])
        provenance={f:['XJBF_MONTH_TABLE_V1'] for f in factors}
        warnings=[]
        contextual=[]
        for name,rec in self.records.items():
            try:
                match=self._match(rec,month_index=month_index,season=season,day_stem=day_stem,day_branch=day_branch,
                                  day_ganzhi=day_ganzhi,earth_ruling_after=earth_ruling_after)
            except Exception as e:
                warnings.append({'factor':name,'type':'FORMULA_ERROR','detail':str(e)})
                continue
            if match:
                factors.append(name)
                provenance.setdefault(name,[]).append(f"{rec['provenance']['work']} 卷{rec['provenance']['volume']} {rec['provenance']['section']}")
                if rec.get('calculation_status')=='MATERIALIZED_CONTEXTUAL_V3': contextual.append(name)
                if rec.get('correction_status'):
                    provenance[name].append(rec['correction_status'])
            if name=='三合' and month_index==12:
                warnings.append({'factor':'三合','type':'OPEN_TEXT_TABLE_CONFLICT','detail':rec.get('source_variant_note')})
        factors=list(dict.fromkeys(factors))
        return {
            'status':'PARTIAL_FACTORS_V2',
            'profile':'XJBF_SIKU_EDITORIAL_FACTOR_PROFILE_V3',
            'month_index':month_index,
            'jie':self.base.months[month_index]['jie'],
            'month_branch':self.base.months[month_index]['month_branch'],
            'season':season,
            'day_ganzhi':day_ganzhi,
            'factors':factors,
            'contextual_factors':contextual,
            'provenance':provenance,
            'warnings':warnings,
            'coverage_note':'75/129 registry labels are materialized across V1+V3. Unmaterialized labels remain unresolved; no inference is performed.'
        }
