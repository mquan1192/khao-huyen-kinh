from dataclasses import dataclass
@dataclass(frozen=True)
class Interval:
 low:int
 high:int
 def __post_init__(self):
  if self.low>self.high: raise ValueError('invalid interval')
 def contains(self,x):return self.low<=x<=self.high
 def is_point(self):return self.low==self.high
 def intersect(self,other):
  lo=max(self.low,other.low);hi=min(self.high,other.high)
  return None if lo>hi else Interval(lo,hi)
def force_point(interval):
 if not interval.is_point(): raise ValueError('uncertain interval cannot be collapsed')
 return interval.low
