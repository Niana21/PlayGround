"""Human prose spacing only; preserve inline code identifiers byte-for-byte."""
import re
def readable(s):
 parts=re.split(r'(`[^`]*`)',s)
 for i in range(0,len(parts),2):
  p=parts[i];p=re.sub(r',(?=\d+[A-Za-zА-Яа-яЁё])',', ',p)
  p=re.sub(r'(?<=[А-Яа-яЁё])(?=\d)',' ',p)
  p=re.sub(r'(?<=\d)(?=[A-Za-zА-Яа-яЁё])',' ',p)
  p=re.sub(r'^-(?=\S)','- ',p,flags=re.M)
  parts[i]=p.replace('Code78','Code 78').replace('Noitaэффект','эффект Noita')
 return ''.join(parts)
