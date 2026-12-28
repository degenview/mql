// Original formatting probe: deterministic mismatched-type formatting for integer, float,
// character, string and pointer specifiers.
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
void WChar(const string name, const string result)
{
   W(name + ".len", (string)StringLen(result));
   W(name + ".code", (string)StringGetCharacter(result, 0));
}
void OnStart()
{
   g_file = FileOpen("fmt_mismatch_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;

   int iv = 42;
   int ineg = -42;
   uint uv = 4000000000;
   long lv = 1234567890123;
   ulong ulv = 18000000000000000000;
   bool bt = true;
   bool bf = false;
   double dv = 1.5;
   double dint = 42.0;
   double d01 = 0.1;
   double dthird = 1.0 / 3.0;
   double dneg = -1.5;
   float f01 = 0.1;
   float fneg = -1.5;
   string stext = "abc";
   color cv = clrRed;
   datetime tv = D'2026.01.02 03:04:05';

   W("d.int", StringFormat("[%d]", iv));
   W("d.neg", StringFormat("[%d]", ineg));
   W("d.uint", StringFormat("[%d]", uv));
   W("d.ulong", StringFormat("[%d]", ulv));
   W("d.long", StringFormat("[%d]", lv));
   W("d.double", StringFormat("[%d]", dv));
   W("d.dint", StringFormat("[%d]", dint));
   W("d.d01", StringFormat("[%d]", d01));
   W("d.d01.u", StringFormat("[%u]", d01));
   W("d.d01.x", StringFormat("[%x]", d01));
   W("d.d01.o", StringFormat("[%o]", d01));
   W("d.dthird", StringFormat("[%d]", dthird));
   W("d.dthird.x", StringFormat("[%x]", dthird));
   W("d.dneg", StringFormat("[%d]", dneg));
   W("d.dneg.x", StringFormat("[%x]", dneg));
   W("d.f01", StringFormat("[%d]", f01));
   W("d.f01.x", StringFormat("[%x]", f01));
   W("d.fneg", StringFormat("[%d]", fneg));
   W("d.fneg.x", StringFormat("[%x]", fneg));
   W("d.bool_true", StringFormat("[%d]", bt));
   W("d.bool_false", StringFormat("[%d]", bf));
   W("d.color", StringFormat("[%d]", cv));
   W("d.datetime", StringFormat("[%d]", tv));
   W("ld.int", StringFormat("[%ld]", iv));
   W("ld.d01", StringFormat("[%ld]", d01));
   W("ll.d01.d", StringFormat("[%lld]", d01));
   W("ll.d01.u", StringFormat("[%llu]", d01));
   W("ll.d01.x", StringFormat("[%llx]", d01));
   W("ll.dneg.d", StringFormat("[%lld]", dneg));
   W("ll.dneg.u", StringFormat("[%llu]", dneg));
   W("ll.dneg.x", StringFormat("[%llx]", dneg));
   W("ll.f01.d", StringFormat("[%lld]", f01));
   W("ll.f01.x", StringFormat("[%llx]", f01));
   W("ll.lit.d", StringFormat("[%lld]", 0.1));

   W("f.double", StringFormat("[%f]", dv));
   W("f.int", StringFormat("[%f]", iv));
   W("f.uint", StringFormat("[%f]", uv));
   W("f.long", StringFormat("[%f]", lv));
   W("f.ulong", StringFormat("[%f]", ulv));
   W("f.float", StringFormat("[%f]", f01));
   W("f.bool_true", StringFormat("[%f]", bt));
   W("f.bool_false", StringFormat("[%f]", bf));
   W("f.color", StringFormat("[%f]", cv));
   W("f.datetime", StringFormat("[%f]", tv));
   W("f.str_num", StringFormat("[%f]", "123"));
   W("f.str_float", StringFormat("[%f]", "1.5"));
   W("e.int", StringFormat("[%e]", iv));
   W("e.double", StringFormat("[%e]", dv));
   W("g.int", StringFormat("[%g]", iv));
   W("g.bool", StringFormat("[%g]", bt));
   W("g.color", StringFormat("[%g]", cv));

   WChar("c.int", StringFormat("%c", 65));
   WChar("c.long", StringFormat("%c", lv));
   WChar("c.double65", StringFormat("%c", 65.0));
   WChar("c.double01", StringFormat("%c", d01));
   WChar("c.float65", StringFormat("%c", (float)65.0));
   WChar("c.bool_true", StringFormat("%c", bt));
   WChar("c.bool_false", StringFormat("%c", bf));
   WChar("c.color", StringFormat("%c", cv));
   WChar("c.datetime", StringFormat("%c", tv));
   WChar("c.ulong", StringFormat("%c", ulv));
   WChar("c.negative", StringFormat("%c", -1));

   W("s.string", StringFormat("[%s]", stext));
   W("s.int", StringFormat("[%s]", iv));
   W("s.uint", StringFormat("[%s]", uv));
   W("s.long", StringFormat("[%s]", lv));
   W("s.ulong", StringFormat("[%s]", ulv));
   W("s.double", StringFormat("[%s]", dv));
   W("s.float", StringFormat("[%s]", f01));
   W("s.bool", StringFormat("[%s]", bt));
   W("s.color", StringFormat("[%s]", cv));
   W("s.datetime", StringFormat("[%s]", tv));

   W("p.int", StringFormat("[%p]", iv));
   W("p.double", StringFormat("[%p]", dv));
   W("p.bool", StringFormat("[%p]", bt));
   W("p.color", StringFormat("[%p]", cv));
   W("p.datetime", StringFormat("[%p]", tv));
   W("p.negative", StringFormat("[%p]", -1));

   W("missing.d", StringFormat("[%d][%d]", 1));

   PrintFormat("FMTMISMATCH:d.d01=%d|u.d01=%u|x.d01=%x|ll.d01=%lld|f.d01=%f|f.int=%f|f.str=%f|c.d01=%c|s.int=%s",
      d01, d01, d01, d01, d01, iv, stext, d01, iv);
   W("done", "1");
   FileClose(g_file);
   Print("FMTMISMATCH_PROBE_DONE");
}
