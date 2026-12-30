// Original MetaEditor warning probe 4: boolean contexts, constant conversions and pure statements.
int TakeInt(int value)
{
   return value;
}
void UseBool(bool value)
{
   Print(value);
}
void Conditions(bool b, int i, double d)
{
   if(1) {}
   if(1.5) {}
   if(-i) {}
   if(~i) {}
   if(i++) {}
   if(i = 1) {}
   if((int)d) {}
   if('a') {}
   if(1 + 2) {}
   if(i * 2) {}
   if(i - 1) {}
   if(i / 2) {}
   if(i % 2) {}
   if(i & 1) {}
   if(i | 1) {}
   if(i ^ 1) {}
   if(i << 1) {}
   if(i >> 1) {}
   if((i + 1)) {}
   if((i + 1) && b) {}
   if(b && (i + 1)) {}
   if(!(i + 1)) {}
   if((i + 1) ? true : false) {}
   if(b ? true : 1) {}
   if(b ? true : (i + 1)) {}
   if(b ? false : d) {}
   bool r1 = b ? true : i;
   bool r2 = b ? true : (i + 1);
   while(i + 1) break;
   for(; i + 1;) break;
   do {} while(i + 1);
   UseBool(i + 1);
   UseBool(b ? i : i);
   Print(r1, r2);
}
void ConstSpans(double d, int i)
{
   int a = -1.5;
   int b = +1.5;
   int c = (int)1.5;
   int e = 1.0 / 3.0;
   int f = 1.5 + 1.5;
   int g = (1.5);
   int h = (int)d;
   short k = 70000 + 0;
   float fl = 1.0 / 5.0;
   uchar uc = 300;
   ushort us = 70000;
   uint ul = -1;
   ulong ull = -1;
   long lneg = -1;
   int ineg = -1;
   double dint = 9007199254740993;
   Print(a, b, c, e, f, g, h, k, fl, uc, us, ul, ull, lneg, ineg, dint, i);
}
void Pure(int x, int y, bool b, double d, string s)
{
   TakeInt(x);
   TakeInt(x) + 1;
   x + TakeInt(y);
   x + y;
   (x);
   (x + y);
   s.Length();
   s.Length() + 1;
   b ? TakeInt(x) : TakeInt(y);
   b ? x + 1 : y + 1;
   x = 1;
   { x; }
   Print(d);
}
void OnStart()
{
   Conditions(true, 1, 2.0);
   ConstSpans(1.5, 1);
   Pure(1, 2, true, 1.5, "a");
}
