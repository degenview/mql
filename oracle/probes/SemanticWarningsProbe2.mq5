// Original MetaEditor warning probe 2: exact warning 39/43/44/95 triggers and columns.
int TakeInt(int value)
{
   return value;
}
bool TakeBool(bool value)
{
   return value;
}
int ReturnInt(double value)
{
   return value;
}
double ReturnDouble()
{
   return 1.5;
}
void Conditions(int i, double d, bool b)
{
   if(i) {}
   if(d) {}
   if(b) {}
   if(TakeInt(i)) {}
   if(b ? i : i) {}
   bool a = b ? i : i;
   bool c = b ? 1 : 2;
   bool e = b ? d : d;
   bool f = b ? (i > 0) : (i < 0);
   bool g = b ? true : false;
   bool h = i;
   bool k = d;
   bool l = TakeInt(i);
   bool m = TakeBool(i);
   bool n = TakeBool(d);
   if((b ? i : i) && true) {}
   if(b && (b ? i : i)) {}
   if(!(b ? i : i)) {}
   if(i && b) {}
   if(b && i) {}
   if(d && b) {}
   if(!i) {}
   if(!d) {}
   int q = b ? 1 : 2;
   UseBool(b ? i : i);
   UseBool(i);
   Conditions(i ? true : false, 1.5, true);
   Print(a, c, e, f, g, h, k, l, m, n, q);
}
void UseBool(bool value)
{
   Print(value);
}
void Narrow(double d, float f, long l, ulong ul, int i, uint u, short sh, char ch, bool b)
{
   int i1 = d;
   short s1 = d;
   char c1 = d;
   uint u1 = d;
   long l1 = d;
   float f1 = d;
   int i2 = f;
   short s2 = f;
   char c2 = f;
   double d2 = f;
   int i3 = l;
   int i4 = ul;
   uint u2 = l;
   long l3 = u;
   int i5 = u;
   short s3 = u;
   int i6 = sh;
   char c3 = sh;
   int i7 = ch;
   double d3 = l;
   float f2 = l;
   double d4 = ul;
   float f3 = ul;
   bool bo1 = d;
   int a = 0;
   a = d;
   a = f;
   a = l;
   a += d;
   a -= l;
   a++;
   int p1 = TakeInt(d);
   int p2 = TakeInt(f);
   int p3 = TakeInt(l);
   bool pb = TakeBool(i);
   int r = ReturnInt(d);
   int r2 = ReturnDouble();
   int t = b ? d : d;
   int t2 = b ? f : f;
   int t3 = b ? l : l;
   int arr[], arr2[2];
   arr = new int[2];
   arr[0] = d;
   int init[2] = {d, d};
   int initc[2] = {1.5, 2.5};
   Print(i1, s1, c1, u1, l1, f1, i2, s2, c2, d2, i3, i4, u2, l3, i5, s3, i6, c3, i7, d3, f2, d4, f3, bo1, p1, p2, p3, pb, r, r2, t, t2, t3, arr2, init, initc);
}
void Constants()
{
   int a = 1.0;
   int b = 1.5;
   float c = 1.5;
   float d = 1.1;
   float e = 1.0 / 3.0;
   short f = 70000;
   char g = 300;
   char h = 255;
   uchar i = -1;
   uint j = -1;
   int k = 0.0;
   int l = -0.0;
   double m = 1;
   int n = 0xFFFFFFFF;
   long o = 1 << 40;
   Print(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o);
}
void NoEffect(int x, double d, bool b, string s)
{
   -x;
   !b;
   ~x;
   b ? x : x;
   (int)d;
   (string)x;
   x & 1;
   x << 1;
   x = 1;
   x += 1;
   ++x;
   x++;
   TakeInt(x);
   s.Length();
   x + d;
   x && b;
   x > 0;
   Print(x, d, b, s);
}
void OnStart()
{
   Conditions(1, 2.0, true);
   Narrow(1.5, 1.5, 5000000000, 5000000000, 1, 1, 2, 3, true);
   Constants();
   NoEffect(3, 1.5, true, "a");
}
