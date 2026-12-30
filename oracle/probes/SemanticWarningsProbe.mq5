// Original MetaEditor warning probe: non-boolean expressions, narrowing conversions and
// expression statements with no effect.
int TakeInt(int value)
{
   return value;
}
void Conditions()
{
   int i = 1;
   double d = 2.0;
   string s = "x";
   bool b = true;
   if(i) {}
   if(d) {}
   if(b) {}
   if(!i) {}
   if(!d) {}
   if(i && b) {}
   if(b && i) {}
   if(i || 0) {}
   if(d && b) {}
   bool c1 = i && d;
   bool c2 = !d;
   bool c3 = b && d;
   bool c4 = d || i;
   int t1 = b ? i : i;
   double t2 = b ? i : d;
   bool t3 = b ? i : i;
   if(b ? i : i) {}
   if(b ? b : b) {}
   int t4 = b ? 1 : 2;
   if(t4) {}
   while(i) break;
   for(; b;) break;
   do {} while(i);
   int cond = i ? 10 : 20;
   bool c5 = i ? true : false;
   Print(s, c1, c2, c3, c4, t1, t2, t3, t4, cond, c5);
}
void Narrowing(double value, long big, int small)
{
   int a = value;
   float f = value;
   short sh = big;
   char ch = big;
   int i = 1.5;
   float cf = 1.5;
   short cs = 70000;
   uint u = -1;
   double back = big;
   char ch2 = value;
   bool flag = value;
   int arr[2];
   arr[0] = value;
   int pass = TakeInt(value);
   int sum = small + value;
   int assign = 0;
   assign = value;
   value = small;
   long widen = small;
   double widen2 = small;
   int fromShort = sh;
   double fromInt = small;
   long fromUint = u;
   Print(a, f, sh, ch, i, cf, cs, u, back, ch2, flag, pass, sum, assign, widen, widen2, fromShort, fromInt, fromUint);
}
void NoEffect(int x, double d, string s)
{
   42;
   x;
   x + 1;
   x == 1;
   s;
   "abc";
   (x + 1);
   d * 2.0;
   true;
   TakeInt(x);
   x++;
   x = 2;
   x += 1;
   ++x;
   x--;
   --x;
   ;
   {}
   { x + 1; }
   x = 1, x + 1;
   Print(x, d, s);
}
void OnStart()
{
   Conditions();
   Narrowing(1.5, 5000000000, 2);
   NoEffect(3, 1.5, "a");
}
