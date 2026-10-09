def same(a,b): return a==b
def opposite_palace(a,b,opposites): return opposites.get(a)==b
def yan(shiji,taiyi): return same(shiji,taiyi)
def qiu(entity_positions,taiyi): return {k:same(v,taiyi) for k,v in entity_positions.items()}
def guan(a,b): return same(a,b)
def ge(entity,taiyi,opposites): return opposite_palace(entity,taiyi,opposites)
def ji(entity,taiyi,adjacent_chen=None,adjacent_palace=None):
    return {'chen': bool(adjacent_chen and (entity,taiyi) in adjacent_chen),'palace': bool(adjacent_palace and (entity,taiyi) in adjacent_palace)}
def po(entity,taiyi,adjacent_chen=None,adjacent_palace=None): return ji(entity,taiyi,adjacent_chen,adjacent_palace)
def full_taiyi_engine_ready(): return False
