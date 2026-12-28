// Original formatting probe: string argument pointer bits across pointer, integer, character
// and float specifiers (the heap address varies per MT5 run).
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
void OnStart()
{
   g_file = FileOpen("fmt_pointer_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;

   double d01 = 0.1;
   double dneg = -1.5;
   float f01 = 0.1;
   string s = "A";

   W("ll.d01.d", StringFormat("[%lld]", d01));
   W("ll.d01.u", StringFormat("[%llu]", d01));
   W("ll.d01.x", StringFormat("[%llx]", d01));
   W("ll.dneg.d", StringFormat("[%lld]", dneg));
   W("ll.dneg.u", StringFormat("[%llu]", dneg));
   W("ll.dneg.x", StringFormat("[%llx]", dneg));
   W("ll.f01.d", StringFormat("[%lld]", f01));
   W("ll.f01.x", StringFormat("[%llx]", f01));
   W("ll.f01.d2", StringFormat("[%lld]", 0.1));

   W("s.p", StringFormat("[%p]", s));
   W("s.llx", StringFormat("[%llx]", s));
   W("s.llu", StringFormat("[%llu]", s));
   W("s.lld", StringFormat("[%lld]", s));
   W("s.d", StringFormat("[%d]", s));
   W("s.u", StringFormat("[%u]", s));
   W("s.x", StringFormat("[%x]", s));
   W("s.o", StringFormat("[%o]", s));
   W("s.c.code", (string)StringGetCharacter(StringFormat("%c", s), 0));
   W("s.e", StringFormat("[%e]", s));
   W("s.g", StringFormat("[%g]", s));
   W("s.f", StringFormat("[%f]", s));

   PrintFormat("FMT5P:d.dbl=%d|u.dbl=%u|x.dbl=%x|ll.dbl=%lld|f.str=%f|e.str=%e|c.str=%c|s.int=%s",
      d01, d01, d01, d01, s, s, s, 42);
   W("done", "1");
   FileClose(g_file);
   Print("FMT5_PROBE_DONE");
}
