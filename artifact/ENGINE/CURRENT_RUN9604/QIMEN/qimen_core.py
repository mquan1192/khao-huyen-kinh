PALACES=tuple(range(1,10));YI=list('戊己庚辛壬癸');QI=list('丁丙乙')
STARS={1:'天蓬',2:'天芮',3:'天沖',4:'天輔',5:'天禽',6:'天心',7:'天柱',8:'天任',9:'天英'}
DOORS={1:'休',8:'生',3:'傷',4:'杜',9:'景',2:'死',7:'驚',6:'開'}
def seq(start,direction): return [((start-1+direction*i)%9)+1 for i in range(9)]
def earth_plate(dun,ju):
 if dun not in {'YANG','YIN'} or ju not in PALACES: raise ValueError
 order=seq(ju,1 if dun=='YANG' else -1);return {p:s for p,s in zip(order,YI+QI)}
def source_ready(): return True
