GEN={'WOOD':'FIRE','FIRE':'EARTH','EARTH':'METAL','METAL':'WATER','WATER':'WOOD'}
CTRL={'WOOD':'EARTH','EARTH':'WATER','WATER':'FIRE','FIRE':'METAL','METAL':'WOOD'}
def kin(palace_element,line_element):
 if palace_element==line_element:return '兄弟'
 if GEN[line_element]==palace_element:return '父母'
 if GEN[palace_element]==line_element:return '子孫'
 if CTRL[line_element]==palace_element:return '官鬼'
 if CTRL[palace_element]==line_element:return '妻財'
 raise ValueError('unknown relation')
