"""Bounded Taiyi release closure from Taiyi Jinjing Shijing source text."""
PROFILE='TAIYI_JINJING_SIKU_DIGITAL_V1'
SPIRITS_16=('地主','陽德','和德','呂申','高叢','太陽','太炅','大神','大威','天道','大武','武德','太蔟','陰主','陰德','大義')
STAGE_ORDER=('太歲所在','太乙所在宮','天目/文昌','計神','始擊','天地二目/主客算','主客大將宮','主客置算')

def spirit_for_slot(slot):
    if not isinstance(slot,int) or not 0 <= slot < 16:
        return {'state':'BLOCKED_OUT_OF_RANGE','profile':PROFILE}
    return {'state':'PROFILE_SPECIFIC','profile':PROFILE,'spirit':SPIRITS_16[slot]}

def eight_stage_order():
    return STAGE_ORDER

def five_generals_gate(*,three_doors_ready,shiji_clear,wenchang_clear,host_guest_generals_clear):
    ready=bool(three_doors_ready and shiji_clear and wenchang_clear and host_guest_generals_clear)
    return {'state':'FIVE_GENERALS_READY' if ready else 'FIVE_GENERALS_BLOCKED','profile':PROFILE,'ready':ready}

def placement_digit(count):
    """Only source-explicit/simple placements are exposed; everything else fails closed."""
    if not isinstance(count,int) or count <= 0:
        return {'state':'BLOCKED_INVALID_COUNT','profile':PROFILE}
    if 1 <= count <= 9:
        return {'state':'PROFILE_SPECIFIC','profile':PROFILE,'digit':count}
    if count == 10:
        return {'state':'PROFILE_SPECIFIC','profile':PROFILE,'digit':1,'basis':'source_explicit_10_to_1'}
    if 20 <= count <= 29:
        return {'state':'PROFILE_SPECIFIC','profile':PROFILE,'digit':count-20,'basis':'source_example_24_to_4_generalized_within_20s'}
    return {'state':'BLOCKED_UNQUALIFIED_COUNT_RULE','profile':PROFILE}

def full_tianmu_sequence_ready():
    return False

def full_engine_ready():
    return False
