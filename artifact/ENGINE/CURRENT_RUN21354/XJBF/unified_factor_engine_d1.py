from __future__ import annotations
from pathlib import Path
from typing import Iterable
import yaml

ROOT = Path(__file__).resolve().parents[2]
STEMS = list('甲乙丙丁戊己庚辛壬癸')
BRANCHES = list('子丑寅卯辰巳午未申酉戌亥')
SEASON_BY_MONTH = {1:'spring',2:'spring',3:'spring',4:'summer',5:'summer',6:'summer',7:'autumn',8:'autumn',9:'autumn',10:'winter',11:'winter',12:'winter'}
TRIGRAM_BRANCH={'坤':'申','乾':'亥','艮':'寅','巽':'巳'}

ALIASES = {
    '兵福':'建','土府':'建','吉期':'除','兵寶':'除','福徳':'滿','天巫':'滿','天狗':'滿',
    '死神':'平','死氣':'定','小耗':'執','大耗':'破','天醫':'成','天喜':'成','生氣':'開',
    '血支':'閉','地火':'月厭','六儀':'厭對','招搖':'厭對',
}

YANDUI = {1:'辰',2:'卯',3:'寅',4:'丑',5:'子',6:'亥',7:'戌',8:'酉',9:'申',10:'未',11:'午',12:'巳'}
XUEJI = {1:'丑',2:'未',3:'寅',4:'申',5:'卯',6:'酉',7:'辰',8:'戌',9:'巳',10:'亥',11:'午',12:'子'}

# 協紀辨方書卷四 line 190. August's transcribed 癸己 is not a valid Ganzhi;
# the active named profile records the rule-derived correction 癸巳 rather than silently changing the witness.
BUJIANG = {
1:{'辛亥','辛丑','辛卯','庚子','庚寅','己亥','己丑','己卯','丁亥','丁丑','丁卯','丙子','丙寅'},
2:{'庚戌','庚子','庚寅','己亥','己丑','丁亥','丁丑','丙戌','丙子','丙寅','乙亥','乙丑'},
3:{'己酉','己亥','己丑','丁酉','丁亥','丁丑','丙戌','丙子','乙酉','乙亥','乙丑','甲戌','甲子'},
4:{'丁酉','丁亥','丙申','丙戌','丙子','乙酉','乙亥','甲申','甲戌','甲子','戊申','戊戌','戊子'},
5:{'丙申','丙戌','乙未','乙酉','乙亥','甲申','甲戌','戊申','戊戌','癸未','癸酉','癸亥'},
6:{'乙未','乙酉','甲午','甲申','甲戌','戊午','戊申','戊戌','癸未','癸酉','壬午','壬申','壬戌'},
7:{'乙巳','乙未','乙酉','甲午','甲申','戊午','戊申','癸巳','癸未','癸酉','壬午','壬申'},
8:{'甲辰','甲午','甲申','戊辰','戊午','戊申','癸巳','癸未','壬辰','壬午','壬申','辛巳','辛未'},
9:{'戊辰','戊午','癸卯','癸巳','癸未','壬辰','壬午','辛卯','辛巳','辛未','庚辰','庚午'},
10:{'癸卯','癸巳','壬寅','壬辰','壬午','辛卯','辛巳','庚寅','庚辰','庚午','己卯','己巳'},
11:{'壬寅','壬辰','辛丑','辛卯','辛巳','庚寅','庚辰','己丑','己卯','己巳','丁丑','丁卯','丁巳'},
12:{'辛丑','辛卯','庚子','庚寅','庚辰','己丑','己卯','丁丑','丁卯','丙子','丙寅','丙辰'},
}

BAFENG_PROFILES = {
    # 協紀辨方書卷五 editorial discussion, kept separate from other witnesses.
    'XJBF_SIKU_BAFENG_EDITORIAL_V1': {
        'spring':{'丁丑','丁巳'}, 'summer':{'甲申','甲辰'}, 'autumn':{'丁未','丁亥'}, 'winter':{'甲戌','甲寅'}
    },
    # 御定星曆考原卷四 歷例 transmission.
    'XLKR_SIKU_BAFENG_LILI_V1': {
        'spring':{'丁丑','己酉'}, 'summer':{'甲申','甲辰'}, 'autumn':{'辛未','丁未'}, 'winter':{'甲戌','甲寅'}
    },
}

COMPONENT_PROFILES = {
    '不將':'XJBF_BUJIANG_SIKU_RULE_DERIVED_CORRECTION_V1',
    '厭對':'XJBF_YANDUI_C23',
    '血忌':'XLKR_SIKU_XUEJI_V1',
    'alias':'XJBF_SIKU_ALIAS_EQUIVALENCE_V1',
}

class UnifiedXJBFFactorEngineD1:
    """Fail-closed unified factor envelope for XJBF date selection.

    It composes pre-existing month-table/V3/C17 operators with later source-backed aliases
    and direct predicates. Context-dependent factors are emitted only when their required
    inputs and named profiles are supplied. This is a traditional-rule engine, not an
    empirical or predictive model.
    """
    def __init__(self):
        self.month_doc=yaml.safe_load((ROOT/'CURRENT_RUN4204/TRACH_NHAT/MONTH_FACTOR_PROFILE_XJBF_V20_31.yaml').read_text(encoding='utf-8'))
        self.months={int(k):v for k,v in self.month_doc['months'].items()}
        self.jianchu=self.month_doc['jianchu_cycle']
        v3=yaml.safe_load((ROOT/'CURRENT_RUN4204/TRACH_NHAT/FACTOR_FORMULAS_XJBF_V3.yaml').read_text(encoding='utf-8'))
        v4=yaml.safe_load((ROOT/'CURRENT_RUN11754/XJBF/FACTOR_FORMULAS_XJBF_V4_C17.yaml').read_text(encoding='utf-8'))
        self.records={r['factor']:r for r in v3['factors']}
        self.records.update({r['factor']:r for r in v4['factors']})

    @staticmethod
    def _selector_matches(selector, stem, branch):
        if selector is None: return False
        selector=TRIGRAM_BRANCH.get(selector,selector)
        return selector==stem or selector==branch

    def _legacy_base(self,month_index,stem,branch,lunar_day):
        m=self.months[month_index]; out=[]; prov={}
        for k in ['天徳','天徳合','月徳','月徳合','月空']:
            if self._selector_matches(m.get(k),stem,branch):
                out.append(k); prov[k]=['XJBF_MONTH_TABLE_V20_31']
        if branch==m['month_branch']:
            out.append('月建'); prov['月建']=['XJBF_MONTH_TABLE_V20_31']
        for k in ['月破','月厭','月刑','月害','劫煞','災煞','月煞']:
            if branch==m[k]: out.append(k); prov[k]=['XJBF_MONTH_TABLE_V20_31']
        offset=(BRANCHES.index(branch)-BRANCHES.index(m['month_branch']))%12
        jc=self.jianchu[offset]; out.append(jc); prov[jc]=['XJBF_JIANCHU_MONTH_PROFILE_V1']
        for x in (f'{stem}日',f'{branch}日'):
            out.append(x); prov[x]=['DIRECT_DAY_SELECTOR']
        if lunar_day is not None:
            if not 1<=lunar_day<=30: raise ValueError('lunar_day must be 1..30')
            if lunar_day==1: out.append('朔');prov['朔']=['LUNAR_DAY_INPUT']
            if lunar_day==15:
                out.extend(['十五日','望日']);prov['十五日']=['LUNAR_DAY_INPUT'];prov['望日']=['LUNAR_DAY_INPUT']
        return out,prov

    def _formula_match(self,r,month_index,season,stem,branch,gz,earth_ruling_after=False):
        t=r['rule_type']; q=r['rule']
        if t=='MONTH_GANZHI_LOOKUP': return gz==str(q[month_index])
        if t=='MONTH_GANZHI_SET': return gz in q[month_index]
        if t=='MONTH_STEM_LOOKUP': return stem==str(q[month_index])
        if t=='MONTH_STEM_SET': return stem in q[month_index]
        if t=='MONTH_BRANCH_LOOKUP': return branch==str(q[month_index])
        if t=='MONTH_BRANCH_SET': return branch in q[month_index]
        if t=='SEASON_STEM_SET': return stem in q[season]
        if t=='SEASON_BRANCH_SET':
            if r['factor']=='母倉' and earth_ruling_after and branch in ['巳','午']: return True
            return branch in q[season]
        if t=='SEASON_GANZHI_SET': return gz in q[season]
        if t=='SEXAGENARY_SET': return gz in q
        if t=='DAY_BRANCH_SET': return branch in q
        if t=='MONTH_TRIAD_OTHER_BRANCHES':
            mb=self.months[month_index]['month_branch']
            for triad in q['triads']:
                if mb in triad: return branch in [b for b in triad if b!=mb]
            return False
        raise ValueError(f'unsupported rule_type {t}')

    @staticmethod
    def _alias_base_present(base,factors):
        return base in factors or f'{base}日' in factors

    def generate(self,*,month_index:int,day_stem:str,day_branch:str,lunar_day:int|None=None,
                 earth_ruling_after:bool=False,context:dict|None=None,bafeng_profile:str|None=None):
        if month_index not in range(1,13): raise ValueError('month_index 1..12 required')
        if day_stem not in STEMS or day_branch not in BRANCHES: raise ValueError('invalid ganzhi component')
        context=context or {}; season=SEASON_BY_MONTH[month_index]; gz=day_stem+day_branch
        factors,prov=self._legacy_base(month_index,day_stem,day_branch,lunar_day)
        warnings=[]; unresolved=[]; profile_trace=dict(COMPONENT_PROFILES)

        for name,r in self.records.items():
            try: hit=self._formula_match(r,month_index,season,day_stem,day_branch,gz,earth_ruling_after)
            except Exception as e:
                warnings.append({'factor':name,'type':'FORMULA_ERROR','detail':str(e)}); continue
            if hit:
                factors.append(name); prov.setdefault(name,[]).append(f"{r['provenance']['work']} 卷{r['provenance']['volume']} {r['provenance']['section']}")

        # Direct C23/C26 rules
        if gz in BUJIANG[month_index]:
            factors.append('不將'); prov['不將']=['欽定協紀辨方書 卷04 陰陽不將','XJBF_BUJIANG_SIKU_RULE_DERIVED_CORRECTION_V1']
        if day_branch==YANDUI[month_index]:
            factors.append('厭對');prov['厭對']=['欽定協紀辨方書 卷04 厭對 正月起辰逆行十二辰']
        if day_branch==XUEJI[month_index]:
            factors.append('血忌');prov['血忌']=['御定星曆考原 卷4 血忌 monthly branch table']

        if bafeng_profile is None:
            unresolved.append({'factor':'八風','reason':'PROFILE_SPLIT_REQUIRED','profiles':tuple(BAFENG_PROFILES)})
        elif bafeng_profile not in BAFENG_PROFILES:
            raise ValueError('unsupported bafeng_profile')
        else:
            profile_trace['八風']=bafeng_profile
            if gz in BAFENG_PROFILES[bafeng_profile][season]:
                factors.append('八風');prov['八風']=[bafeng_profile]

        # Context-dependent seasonal/day-membership factors.
        if earth_ruling_after:
            if context.get('土王用事後_profile') in {'GJLK_SIKU_TUWANG_CE_PROFILE_V1','XLKR_SIKU_TUWANG_18D_BEFORE_SILI_V1'}:
                p=context.get('土王用事後_profile'); factors.append('土王用事後');prov['土王用事後']=['土於四立之前各旺一十八日',p]
            else:
                unresolved.append({'factor':'土王用事後','reason':'EXPLICIT_PROFILE_REQUIRED'})
        if context.get('fushe_day') is True:
            if context.get('伏社日_profile'):
                p=context.get('伏社日_profile'); factors.append('伏社日');prov['伏社日']=['推步捷例 named profile',str(p)]
            else:
                unresolved.append({'factor':'伏社日','reason':'EXPLICIT_PROFILE_REQUIRED'})

        # Explicit same-position aliases. No alias is inferred unless its base factor is active.
        snapshot=set(factors)
        for alias,base in ALIASES.items():
            if self._alias_base_present(base,snapshot):
                factors.append(alias);prov.setdefault(alias,[]).append(f'欽定協紀辨方書 explicit same-position alias: {alias}={base}')
        factors=list(dict.fromkeys(factors))
        return {
            'status':'D1_UNIFIED_FACTOR_ENVELOPE', 'profile':'XJBF_D1_UNIFIED_FACTOR_PROFILE_V0_10_DEV',
            'month_index':month_index,'month_branch':self.months[month_index]['month_branch'],'season':season,'day_ganzhi':gz,
            'factors':factors,'provenance':prov,'component_profiles':profile_trace,'warnings':warnings,'unresolved':unresolved,
            'operator_inventory':{'candidate_labels':129,'rule_body_materialized':129,'universal_operator_claim':False},
            'claim_class':'TRADITIONAL_RULE','empirical_claim':False,'canonical_promotion':False,
        }
