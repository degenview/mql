// Original MetaEditor warning probe: operator precedence pairs and non-warnings.
void OnStart()
{
   bool a = true, b = true, c = true, d = true;
   int i = 1, j = 2, k = 3;
   bool r;
   r = a && b || c;
   r = a || b && c;
   r = a && b || c && d;
   r = (a && b) || c;
   r = a && (b || c);
   r = (a && b || c);
   r = a || b || c && d;
   r = a && b && c || d;
   r = a && b || c || d;
   r = a || b && c || d;
   r = a && b && c || d && a;
   r = a || b && c || d && a;
   r = (a || b) && (c || d);
   r = a && (b || c) && d;
   if(a && b || c) r = d;
   while(a && b || c) { break; }
   for(; a && b || c;) { break; }
   do { } while(a && b || c);
   r = a && b || c ? d : a;
   i = 1 << 2 * 3;
   i = 1 * 2 << 3;
   i = 1 << 2 + j;
   i = 1 + 2 << 3;
   i = 1 << 2 - j;
   i = 1 - 2 << 3;
   i = 1 >> 2 + j;
   i = 1 + 2 >> 3;
   i = 1 << 2 / 3;
   i = 1 / 2 << 3;
   i = 1 << 2 % 3;
   i = 1 % 2 << 3;
   i = 1 << 2 >> 3;
   i = 1 << 2 + 3 >> 4;
   i = (1 << 2) + 3;
   i = 1 << (2 + 3);
   i = 1 | 2 << 3;
   i = i & 3 == 1;
   Print(r, i);
}
