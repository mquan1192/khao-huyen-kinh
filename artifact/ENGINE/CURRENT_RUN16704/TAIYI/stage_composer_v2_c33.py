STAGES=('太歲所在','太乙所在宮','天目/文昌','計神','始擊','天地二目/主客算','主客大將宮','主客置算')
def plan(inputs):
    trace=[]
    required={'太歲所在':'taisui','太乙所在宮':'taiyi','天目/文昌':'tianmu','計神':'jishen','始擊':'shiji','天地二目/主客算':'host_guest_counts','主客大將宮':'generals','主客置算':'final_counts'}
    for stage in STAGES:
        key=required[stage]
        if inputs.get(key) is None: return {'state':'BLOCKED_MISSING_STAGE','stage':stage,'trace':trace}
        trace.append(stage)
    return {'state':'PROFILE_SPECIFIC_8_STAGE_COMPOSITION_READY','trace':trace}
def partial_run(inputs):
    r=plan(inputs)
    return r if r['state'].startswith('BLOCKED') else {'state':'PROFILE_SPECIFIC_COMPOSED','trace':r['trace']}
def full_cross_tradition_engine(): return False
