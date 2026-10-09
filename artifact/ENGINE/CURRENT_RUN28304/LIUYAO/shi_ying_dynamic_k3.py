PROFILE='ZENSHAN_BUYI_MAIN_K3'
WORLD_BY_STAGE={0:6,1:1,2:2,3:3,4:4,5:5,6:4,7:3}
RESP={1:4,2:5,3:6,4:1,5:2,6:3}

def shi_ying(palace_stage:int):
    if palace_stage not in WORLD_BY_STAGE: return {'state':'INVALID_PALACE_STAGE','profile':PROFILE}
    w=WORLD_BY_STAGE[palace_stage]
    return {'state':'READY','world_line':w,'responding_line':RESP[w],'profile':PROFILE}

def change_lines(lines:list[int], moving_lines:list[int]):
    if len(lines)!=6 or any(x not in (0,1) for x in lines): return {'state':'INVALID_HEXAGRAM','profile':PROFILE}
    if any(i<1 or i>6 for i in moving_lines): return {'state':'INVALID_MOVING_LINE','profile':PROFILE}
    out=list(lines)
    for i in set(moving_lines): out[i-1]=1-out[i-1]
    return {'state':'READY','original':list(lines),'changed':out,'moving_lines':sorted(set(moving_lines)),'profile':PROFILE,'changed_line_effect_scope':'SAME_POSITION_ONLY'}

def changed_line_relation(line_index:int, relation:str):
    if line_index<1 or line_index>6: return {'state':'INVALID_LINE','profile':PROFILE}
    return {'state':'READY','line':line_index,'relation':relation,'scope':'CHANGED_LINE_TO_ITS_ORIGINAL_POSITION_ONLY','profile':PROFILE}
