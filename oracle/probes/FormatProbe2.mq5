int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
void OnStart()
{
   g_file = FileOpen("fmt_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   W("s.int", StringFormat("[%s]", 42));
   W("s.double", StringFormat("[%s]", 1.5));
   W("s.bool", StringFormat("[%s]", true));
   W("s.color", StringFormat("[%s]", clrRed));
   W("s.datetime", StringFormat("[%s]", D'2026.01.02 03:04:05'));
   W("f.str", StringFormat("[%f]", "1.5"));
   W("c.str", StringFormat("[%c]", "A"));
   W("p.neg", StringFormat("[%p]", -1));
   W("p.width", StringFormat("[%20p]", 123));
   W("p.flags", StringFormat("[%+p]", 123));
   W("hu", StringFormat("[%hu]", -1));
   W("hd_big", StringFormat("[%hd]", 70000));
   W("hx", StringFormat("[%hx]", 70000));
   W("I32d", StringFormat("[%I32d]", 1234567890123));
   W("Ix", StringFormat("[%Ix]", 1234567890123));
   W("llu", StringFormat("[%llu]", -1));
   W("lld_neg", StringFormat("[%lld]", -1234567890123));
   W("l_x", StringFormat("[%lx]", 1234567890123));
   W("g_alt_zero", StringFormat("[%#g]", 0.0));
   W("g_alt_exp", StringFormat("[%#.3g]", 12345.0));
   W("g_alt_round", StringFormat("[%#.4g]", 1.0));
   W("f_alt_nan", StringFormat("[%#f]", StringToDouble("nan")));
   W("F_str", StringFormat("[%F]", 1.5));
   W("percent", StringFormat("100%% %d", 1));
   W("trailing2", StringFormat("abc%", 1));
   FileClose(g_file);
   Print("FMT_PROBE2_DONE");
}
