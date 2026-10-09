# Source profile: 欽定協紀辨方書卷02 大遊年變卦
# Named profile only; not a universal Feng Shui rule.
TRIGRAM_BITS={
    '乾':(1,1,1),'兌':(1,1,0),'離':(1,0,1),'震':(1,0,0),
    '巽':(0,1,1),'坎':(0,1,0),'艮':(0,0,1),'坤':(0,0,0),
}
BITS_TRIGRAM={v:k for k,v in TRIGRAM_BITS.items()}
RELATION_BY_FLIPS={
    (2,):'生氣',       # 上一爻變
    (0,1):'天醫',      # 下二爻變
    (0,1,2):'延年',    # 三爻俱變
    ():'伏位',
    (0,):'禍害',
    (1,):'絕命',
    (0,2):'六煞',
    (1,2):'五鬼',
}
CLASS={'生氣':'AUSPICIOUS','天醫':'AUSPICIOUS','延年':'AUSPICIOUS','伏位':'SUPPORT',
       '禍害':'INAUSPICIOUS','絕命':'INAUSPICIOUS','六煞':'INAUSPICIOUS','五鬼':'INAUSPICIOUS'}

def flipped_indices(a,b):
    if a not in TRIGRAM_BITS or b not in TRIGRAM_BITS: raise ValueError('unknown trigram')
    x,y=TRIGRAM_BITS[a],TRIGRAM_BITS[b]
    return tuple(i for i,(u,v) in enumerate(zip(x,y)) if u!=v)

def relation(house,direction):
    flips=flipped_indices(house,direction)
    star=RELATION_BY_FLIPS.get(flips)
    if star is None: return {'state':'BLOCKED_UNMAPPED_TRANSFORM','house':house,'direction':direction,'flips':flips}
    return {'state':'PROFILE_SPECIFIC_RESULT','profile':'XIEJI_DA_YOU_NIAN_L1','house':house,'direction':direction,'star':star,'class':CLASS[star],'flips':flips}
