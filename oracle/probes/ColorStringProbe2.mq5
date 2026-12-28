// Original StringToColor component probe: parse first/second/third positions and separators.
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
string ShowColor(const color c)
{
   return ColorToString(c, false);
}
void OnStart()
{
   g_file = FileOpen("color_string_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;

   string tokens[] = {
      "5", "-5", "+5", " -5", "  +5", "- 5", "+ 5", "--5", "++5", "-+5", "+-5",
      "-abc5", "abc5", "12abc", "1.9", "1e2", "0x10", "-0x10", "+0x10", "0x",
      "0x1G", "0x10foo", "0b11", "#10", "50%", "(1)", "_10", "  -5  ",
      "2147483647", "2147483648", "2147483649", "4294967295", "4294967296",
      "4294967297", "8589934591", "8589934592", "9223372036854775806",
      "9223372036854775807", "9223372036854775808", "18446744073709551614",
      "18446744073709551615", "18446744073709551616", "100000000000000000000",
      "-2147483647", "-2147483648", "-2147483649", "-4294967295",
      "-4294967296", "-4294967297", "-9223372036854775807",
      "-9223372036854775808", "-18446744073709551615",
      "-18446744073709551616",
      "0x7F", "0x80", "0xFF", "0x100", "0xFFFF", "0x10000", "0x7FFFFFFF",
      "0x80000000", "0xFFFFFFFF", "0x100000000", "0x100000001", "0xFFFFFFFFF",
      "0x7FFFFFFFFFFFFFFF", "0x8000000000000000", "0xFFFFFFFFFFFFFFFF",
      "0x10000000000000000", "0x10000000000000001",
      "-0x7F", "-0xFF", "-0x100", "-0x80000000", "-0xFFFFFFFF",
      "-0x100000000", "-0x8000000000000000", "-0xFFFFFFFFFFFFFFFF",
      "-0x10000000000000000"
   };
   for(int i = 0; i < ArraySize(tokens); i++)
   {
      string token = tokens[i];
      string key = IntegerToString(i);
      W("token." + key, token);
      W("first." + key, ShowColor(StringToColor(token)));
      W("second." + key, ShowColor(StringToColor("1," + token + ",3")));
      W("third." + key, ShowColor(StringToColor("1,2," + token)));
      W("sti." + key, IntegerToString(StringToInteger(token)));
   }

   string inputs[] = {
      ",1,2", ",,1,2", ",,,1", ",1", ",", ",,", ",,,", "1,,2", "1,,,2",
      "1,2,3,4", "1,2,3,4,5", "1, 2, 3", ", 1 , 2 ", "  ,1,2",
      "1,2,3abc", "1,2,3,", "0,0,0", "256,256,256", "300,300,300",
      "-1,-1,-1", "1,-1,-1", "-1,1,-1", "-1,-1,1"
   };
   for(int i = 0; i < ArraySize(inputs); i++)
   {
      string key = IntegerToString(i);
      W("input." + key, inputs[i]);
      W("comma." + key, ShowColor(StringToColor(inputs[i])));
   }

   W("done", "1");
   FileClose(g_file);
   Print("COLOR_STRING_PROBE2_DONE");
}
