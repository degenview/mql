// Original MetaEditor warning probe 3: boolean-context and narrowing warning contexts.
int TakeInt(int value)
{
   return value;
}
bool TakeBool(bool value)
{
   return value;
}
void UseBool(bool value)
{
   Print(value);
}
int ReturnFromDouble(double value)
{
   return value;
}
void Conditions(bool b, int i, double d)
{
   if(i + 1) {}
   if(i == 1) {}
   if(i) {}
   if((i)) {}
   if(+i) {}
   if(TakeInt(i)) {}
   if(b ? i : i) {}
   if(b ? i + 1 : i) {}
   if((b ? i : i) + 1) {}
   if(b ? d : d) {}
   if(b ? 1 : 2) {}
   while(b ? i : i) break;
   for(; b ? i : i;) break;
   do {} while(b ? i : i);
   bool a = (b ? i : i);
   bool c = i + 1;
   bool e = i;
   bool f = TakeInt(i);
   UseBool(i + 1);
   UseBool(b ? i : i);
   UseBool(i);
   if(!(b ? i : i)) {}
   if((b ? i : i) == 1) {}
   if(b ? true : (i > 0)) {}
   bool x = b && (b ? i : i);
   bool y = (b ? i : i) && b;
   bool z = b || (b ? i : i);
   bool w = !(b ? i : i);
   if((b ? i : i) ? true : false) {}
   bool mixed = b ? true : 1;
   Print(a, c, e, f, x, y, z, w);
}
void Defaults(int a = 1.5, short b = 70000)
{
   Print(a, b);
}
void OnStart()
{
   Conditions(true, 1, 2.0);
   UseBool(false);
   int r = ReturnFromDouble(1.5);
   int v = TakeInt(1.5);
   Defaults();
   Print(r, v);
}
