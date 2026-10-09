from __future__ import annotations

STEMS = list('甲乙丙丁戊己庚辛壬癸')
GENG = STEMS.index('庚')
WU = STEMS.index('戊')

SANFU_PROFILE = 'TBJL_DAOGUANG_FIXED_LIQIU_GENG_V1'
ERSHE_FIFTH_WU_PROFILE = 'TBJL_FIFTH_WU_AFTER_SILI_V1'
ERSHE_NEAREST_WU_PROFILE = 'TBJL_NEAREST_WU_EQUINOX_V1'
TUWANG_PROFILE = 'XLKR_SIKU_TUWANG_18D_BEFORE_SILI_V1'


def _stem(sexagenary_index:int)->int:
    if not isinstance(sexagenary_index,int):
        raise TypeError('sexagenary_index must be int')
    return sexagenary_index % 10


def nth_stem_on_or_after(day_ordinal:int, sexagenary_index:int, target_stem:int, n:int=1)->int:
    if n < 1:
        raise ValueError('n must be >=1')
    offset = (target_stem - _stem(sexagenary_index)) % 10 + 10 * (n - 1)
    return day_ordinal + offset


def nearest_stem_days(center_day:int, center_sex:int, target_stem:int=WU):
    candidates=[]
    for delta in range(-9,10):
        if (center_sex + delta) % 10 == target_stem:
            candidates.append(center_day + delta)
    distance=min(abs(day-center_day) for day in candidates)
    return sorted(day for day in candidates if abs(day-center_day)==distance)


def sanfu_days(*, xiazhi_day:int, xiazhi_sex:int, liqiu_day:int, liqiu_sex:int, profile:str):
    if profile != SANFU_PROFILE:
        raise ValueError('unsupported sanfu profile')
    # 推步捷例: 夏至後第三庚/第四庚; 立秋後第一庚. Its later note fixes a Liqiu-Geng day
    # itself as Mofu regardless of the older noon split. This profile explicitly selects that reading.
    return {
        '初伏': nth_stem_on_or_after(xiazhi_day,xiazhi_sex,GENG,3),
        '中伏': nth_stem_on_or_after(xiazhi_day,xiazhi_sex,GENG,4),
        '末伏': nth_stem_on_or_after(liqiu_day,liqiu_sex,GENG,1),
    }


def ershe_days(*, profile:str, lichun_day:int|None=None, lichun_sex:int|None=None,
               liqiu_day:int|None=None, liqiu_sex:int|None=None,
               chunfen_day:int|None=None, chunfen_sex:int|None=None,
               qiufen_day:int|None=None, qiufen_sex:int|None=None):
    if profile == ERSHE_FIFTH_WU_PROFILE:
        vals=(lichun_day,lichun_sex,liqiu_day,liqiu_sex)
        if any(v is None for v in vals):
            raise ValueError('lichun/liqiu day+sex required for fifth-Wu profile')
        return {
            '春社':[nth_stem_on_or_after(lichun_day,lichun_sex,WU,5)],
            '秋社':[nth_stem_on_or_after(liqiu_day,liqiu_sex,WU,5)],
        }
    if profile == ERSHE_NEAREST_WU_PROFILE:
        vals=(chunfen_day,chunfen_sex,qiufen_day,qiufen_sex)
        if any(v is None for v in vals):
            raise ValueError('chunfen/qiufen day+sex required for nearest-Wu profile')
        return {
            '春社':nearest_stem_days(chunfen_day,chunfen_sex,WU),
            '秋社':nearest_stem_days(qiufen_day,qiufen_sex,WU),
        }
    raise ValueError('unsupported ershe profile')


def tuwang_intervals(*, lichun_day:int, lixia_day:int, liqiu_day:int, lidong_day:int, profile:str):
    if profile != TUWANG_PROFILE:
        raise ValueError('unsupported tuwang profile')
    # 御定星曆考原卷一: 土於四立之前各旺一十八日.
    return {name:(day-18, day-1) for name,day in {
        '立春前':lichun_day,'立夏前':lixia_day,'立秋前':liqiu_day,'立冬前':lidong_day
    }.items()}


def build_special_context(*, day_ordinal:int,
                          sanfu_profile:str|None=None, ershe_profile:str|None=None,
                          tuwang_profile:str|None=None, **terms):
    out={
        'day_ordinal':day_ordinal,
        'fushe_day':False,
        'fushe_membership':[],
        '伏社日_profile':None,
        'earth_ruling_after':False,
        '土王用事後_profile':None,
        'unresolved':[],
        'claim_class':'TRADITIONAL_RULE',
        'empirical_claim':False,
        'canonical_promotion':False,
    }
    if sanfu_profile:
        sf=sanfu_days(xiazhi_day=terms['xiazhi_day'],xiazhi_sex=terms['xiazhi_sex'],
                      liqiu_day=terms['liqiu_day'],liqiu_sex=terms['liqiu_sex'],profile=sanfu_profile)
        for name,d in sf.items():
            if day_ordinal==d: out['fushe_membership'].append(name)
    if ershe_profile:
        es=ershe_days(profile=ershe_profile,
                      lichun_day=terms.get('lichun_day'),lichun_sex=terms.get('lichun_sex'),
                      liqiu_day=terms.get('liqiu_day'),liqiu_sex=terms.get('liqiu_sex'),
                      chunfen_day=terms.get('chunfen_day'),chunfen_sex=terms.get('chunfen_sex'),
                      qiufen_day=terms.get('qiufen_day'),qiufen_sex=terms.get('qiufen_sex'))
        for name,days in es.items():
            if day_ordinal in days: out['fushe_membership'].append(name)
    if sanfu_profile or ershe_profile:
        out['fushe_day']=bool(out['fushe_membership'])
        out['伏社日_profile']={
            'sanfu':sanfu_profile,
            'ershe':ershe_profile,
        }
    else:
        out['unresolved'].append({'factor':'伏社日','reason':'EXPLICIT_PROFILE_REQUIRED'})

    if tuwang_profile:
        intervals=tuwang_intervals(lichun_day=terms['lichun_day'],lixia_day=terms['lixia_day'],
                                   liqiu_day=terms['liqiu_day'],lidong_day=terms['lidong_day'],profile=tuwang_profile)
        active=[name for name,(a,b) in intervals.items() if a <= day_ordinal <= b]
        out['earth_ruling_after']=bool(active)
        out['土王用事後_profile']=tuwang_profile
        out['tuwang_membership']=active
    else:
        out['unresolved'].append({'factor':'土王用事後','reason':'EXPLICIT_PROFILE_REQUIRED'})
    return out
