// Original formatting corner probe for MT5 build oracle.
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
void Specials(const string label, const double value)
{
   W(label + ".F", StringFormat("%f", value));
   W(label + ".Fup", StringFormat("%F", value));
   W(label + ".e", StringFormat("%e", value));
   W(label + ".E", StringFormat("%E", value));
   W(label + ".g", StringFormat("%g", value));
   W(label + ".G", StringFormat("%G", value));
   W(label + ".p2f", StringFormat("%.2f", value));
   W(label + ".p0f", StringFormat("%.0f", value));
   W(label + ".w10f", StringFormat("[%10f]", value));
   W(label + ".lw10f", StringFormat("[%-10f]", value));
   W(label + ".z10f", StringFormat("[%010f]", value));
   W(label + ".plusf", StringFormat("[%+f]", value));
   W(label + ".spacef", StringFormat("[% f]", value));
   W(label + ".hashf", StringFormat("[%#.0f]", value));
   W(label + ".s", StringFormat("%s", value));
}
void OnStart()
{
   g_file = FileOpen("fmt_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;
   string ztxt = "0.0";
   double z = StringToDouble(ztxt);
   double neg_nan = MathSqrt(-1.0);
   double pos_nan = StringToDouble("nan");
   double neg_nan2 = StringToDouble("-nan");
   double pos_inf = StringToDouble("inf");
   double neg_inf = StringToDouble("-inf");
   double div_nan = z / z;
   double div_inf = 1.0 / z;
   double div_ninf = -1.0 / z;
   W("vals.neg_nan.isnan", MathIsValidNumber(neg_nan) ? "valid" : "nan");
   W("vals.pos_nan.isnan", MathIsValidNumber(pos_nan) ? "valid" : "nan");
   W("vals.neg_nan2.isnan", MathIsValidNumber(neg_nan2) ? "valid" : "nan");
   W("vals.pos_inf.isinf", (pos_inf > 1e300) ? "inf" : "other");
   W("vals.neg_inf.isinf", (neg_inf < -1e300) ? "inf" : "other");
   Specials("nan_neg", neg_nan);
   Specials("nan_pos", pos_nan);
   Specials("nan_litneg", neg_nan2);
   Specials("inf_pos", pos_inf);
   Specials("inf_neg", neg_inf);
   W("nan_div.f", StringFormat("%f", div_nan));
   W("nan_div.g", StringFormat("%g", div_nan));
   W("inf_div.f", StringFormat("%f", div_inf));
   W("inf_div.G", StringFormat("%G", div_inf));
   W("ninf_div.e", StringFormat("%e", div_ninf));

   W("p.int", StringFormat("[%p]", 123));
   W("p.double", StringFormat("[%p]", 1.5));
   W("p.none", StringFormat("[%p]", 0));

   long big = 1234567890123;
   int small = 42;
   W("len.ld", StringFormat("[%ld]", big));
   W("len.lld", StringFormat("[%lld]", big));
   W("len.I64d", StringFormat("[%I64d]", big));
   W("len.Id", StringFormat("[%Id]", big));
   W("len.hd", StringFormat("[%hd]", small));
   W("len.hhd", StringFormat("[%hhd]", small));
   W("len.lu", StringFormat("[%lu]", big));
   W("len.llx", StringFormat("[%llx]", big));
   W("len.I64x", StringFormat("[%I64x]", big));
   W("len.lf", StringFormat("[%lf]", 1.5));
   W("len.Lf", StringFormat("[%Lf]", 1.5));
   W("len.llf", StringFormat("[%llf]", 1.5));
   W("len.zu", StringFormat("[%zu]", small));
   W("len.zd", StringFormat("[%zd]", small));
   W("len.d_long", StringFormat("[%d]", big));
   W("len.u_long", StringFormat("[%u]", big));
   W("len.x_long", StringFormat("[%x]", big));
   W("len.d_negative", StringFormat("[%d]", -42));
   W("len.ld_negative", StringFormat("[%ld]", -big));

   W("alt.hasho", StringFormat("[%#o]", 8));
   W("alt.hashO", StringFormat("[%#O]", 8));
   W("alt.hashx", StringFormat("[%#x]", 255));
   W("alt.hashX", StringFormat("[%#X]", 255));
   W("alt.hashx0", StringFormat("[%#x]", 0));
   W("alt.hasho0", StringFormat("[%#o]", 0));
   W("alt.hashg", StringFormat("[%#g]", 1.5));
   W("alt.hashG", StringFormat("[%#G]", 1.5));
   W("alt.hashg2", StringFormat("[%#.3g]", 1.5));
   W("alt.hashf0", StringFormat("[%#.0f]", 1.5));
   W("alt.hashf2", StringFormat("[%#.2f]", 1.5));
   W("alt.hashe", StringFormat("[%#e]", 1.5));
   W("flags.z8p2", StringFormat("[%08.2f]", 1.5));
   W("flags.lz8", StringFormat("[%-08d]", 42));
   W("flags.spz5", StringFormat("[% 05d]", 42));
   W("flags.plz5", StringFormat("[%+05d]", 42));
   W("flags.plus_space", StringFormat("[%+ d]", 42));
   W("flags.space_plus", StringFormat("[% +d]", 42));
   W("flags.prec_int", StringFormat("[%.5d]", 42));
   W("flags.prec_neg", StringFormat("[%.5d]", -42));
   W("flags.prec_zero", StringFormat("[%.0d]", 0));
   W("flags.prec_int0", StringFormat("[%.0d]", 42));
   W("flags.prec_x", StringFormat("[%#.5x]", 255));
   W("flags.width_prec", StringFormat("[%8.3f]", -1.2345));
   W("flags.minus_width", StringFormat("[%-8.3f]", 1.2345));
   W("flags.zero_neg", StringFormat("[%08d]", -42));
   W("flags.zero_hex", StringFormat("[%08x]", 255));
   W("flags.zero_hex_hash", StringFormat("[%#08x]", 255));

   W("str.prec_zero", StringFormat("[%.0s]", "abcdef"));
   W("str.width_prec", StringFormat("[%8.3s]", "abcdef"));
   W("str.empty", StringFormat("[%5s]", ""));
   W("missing.d", StringFormat("[%d][%d]", 1));
   W("extra", StringFormat("[%d]", 1, 2, 3));
   W("trailing", StringFormat("abc%", 1));

   string smile = ShortToString(0x263A);
   string accent = ShortToString(0x00E9);
   W("uni.len", (string)StringLen(smile) + "|" + (string)StringLen(accent) + "|" + (string)StringLen("a" + accent + "b"));
   string cf = StringFormat("%c", 0x263A);
   W("uni.c.len", (string)StringLen(cf));
   if(StringLen(cf) > 0)
      W("uni.c.code", (string)StringGetCharacter(cf, 0));
   string sf = StringFormat("[%4s]", smile);
   W("uni.s.len", (string)StringLen(sf));
   string sp = StringFormat("[%.1s]", "a" + accent + "b");
   W("uni.s.prec.len", (string)StringLen(sp));
   string sce = StringFormat("%c", 0x00E9);
   if(StringLen(sce) > 0)
      W("uni.c.accent", (string)StringGetCharacter(sce, 0));
   string cbig = StringFormat("%c", 0x1F600);
   W("uni.c.big.len", (string)StringLen(cbig));
   if(StringLen(cbig) > 0)
      W("uni.c.big.code", (string)StringGetCharacter(cbig, 0));

   FileClose(g_file);
   Print("FMT_PROBE_DONE");
}
