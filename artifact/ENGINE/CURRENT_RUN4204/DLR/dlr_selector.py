from __future__ import annotations
from dataclasses import dataclass
from typing import Optional

@dataclass
class DLRInput:
    special_state: Optional[str]=None  # FUYIN | FANYIN | BAZHUAN | None
    direct_lower_over_upper: int=0
    direct_upper_over_lower: int=0
    direct_candidates_resolved_by_biyong: bool=False
    direct_candidates_resolved_by_shehai: bool=False
    remote_shen_ke_ri: int=0
    remote_ri_ke_shen: int=0
    incomplete_four_lessons: bool=False
    day_polarity: str='GANG'  # GANG | ROU


def select_branch(x:DLRInput):
    """Select the 景祐九宗門 branch from precomputed lesson features.

    This function does not calculate four lessons or 涉害 depth. It refuses to fake a
    final choice when a required tie-break feature is missing.
    """
    if x.special_state=='FUYIN':
        return {'branch':'FUYIN','status':'ROUTED_SPECIAL'}
    if x.special_state=='FANYIN':
        return {'branch':'FANYIN','status':'ROUTED_SPECIAL'}
    if x.special_state=='BAZHUAN':
        return {'branch':'BAZHUAN','status':'ROUTED_SPECIAL'}

    # Direct 克: source gives 下克上 first, then 上克下.
    if x.direct_lower_over_upper>0 or x.direct_upper_over_lower>0:
        preferred='XIA_KE_SHANG' if x.direct_lower_over_upper>0 else 'SHANG_KE_XIA'
        n=x.direct_lower_over_upper if x.direct_lower_over_upper>0 else x.direct_upper_over_lower
        if n==1:
            return {'branch':'ZEIKE_DIRECT','preferred':preferred,'status':'ROUTED'}
        if x.direct_candidates_resolved_by_biyong:
            return {'branch':'BIYONG','preferred':preferred,'status':'ROUTED'}
        if x.direct_candidates_resolved_by_shehai:
            return {'branch':'SHEHAI','preferred':preferred,'status':'ROUTED'}
        return {'branch':'DIRECT_KE_TIE','preferred':preferred,'status':'BLOCKED_NEEDS_BIYONG_SHEHAI'}

    # Remote 克: 神遙克日 before 日遙克神.
    if x.remote_shen_ke_ri>0:
        return {'branch':'YAOKE_SHEN_KE_RI','status':'ROUTED' if x.remote_shen_ke_ri==1 else 'BLOCKED_NEEDS_BIYONG_SHEHAI'}
    if x.remote_ri_ke_shen>0:
        return {'branch':'YAOKE_RI_KE_SHEN','status':'ROUTED' if x.remote_ri_ke_shen==1 else 'BLOCKED_NEEDS_BIYONG_SHEHAI'}

    if x.incomplete_four_lessons:
        return {'branch':'BIEZE','status':'ROUTED'}
    return {'branch':'MAOXING','polarity':x.day_polarity,'status':'ROUTED'}
