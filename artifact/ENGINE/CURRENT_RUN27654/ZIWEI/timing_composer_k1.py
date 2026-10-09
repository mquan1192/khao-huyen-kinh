from __future__ import annotations
from dataclasses import dataclass
from typing import Any

PROFILE='ZIWEI_QUANSHU_TIMING_K1'
_ALLOWED={'FAVORABLE','ADVERSE','MIXED','UNRESOLVED'}

@dataclass(frozen=True)
class TimingLayer:
    name: str
    state: str
    signals: tuple[str,...]=()


def _layer(name:str, obj:dict[str,Any]|None)->TimingLayer:
    obj=obj or {}
    state=str(obj.get('state','UNRESOLVED')).upper()
    if state not in _ALLOWED: state='UNRESOLVED'
    sig=tuple(str(x) for x in obj.get('signals',[]) if x is not None)
    return TimingLayer(name,state,sig)


def compose(major=None, minor=None, year=None):
    layers=[_layer('DA_XIAN',major),_layer('XIAO_XIAN',minor),_layer('TAI_SUI',year)]
    adverse=sum(x.state=='ADVERSE' for x in layers); fav=sum(x.state=='FAVORABLE' for x in layers)
    if adverse>=2: interaction='TRADITIONAL_COMPOUND_ADVERSE_SIGNAL'
    elif fav>=2: interaction='TRADITIONAL_COMPOUND_FAVORABLE_SIGNAL'
    elif adverse and fav: interaction='MIXED_REQUIRES_CONTEXT'
    else: interaction='NO_COMPOUND_CLASS'
    return {
      'profile':PROFILE,
      'layers':[{'name':x.name,'state':x.state,'signals':list(x.signals)} for x in layers],
      'interaction':interaction,
      'deterministic_forecast':False,
      'claim_boundary':'TRADITIONAL_TIMING_SIGNAL_NOT_EMPIRICAL_FORECAST',
    }
