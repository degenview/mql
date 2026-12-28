// Original probe: StringSplit leading empties, long-to-int casts and remaining StringToColor prefixes.
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
string ShowColor(const color c)
{
   return ColorToString(c, false);
}
void Split(const string label, const string text)
{
   string parts[];
   int count = StringSplit(text, ',', parts);
   W("split." + label + ".count", IntegerToString(count));
   for(int i = 0; i < count; i++)
      W("split." + label + "." + IntegerToString(i), "[" + parts[i] + "]");
}
void Token(const string label, const string token)
{
   W("tok." + label + ".first", ShowColor(StringToColor(token)));
   W("tok." + label + ".second", ShowColor(StringToColor("1," + token + ",3")));
   W("tok." + label + ".third", ShowColor(StringToColor("1,2," + token)));
}
void OnStart()
{
   g_file = FileOpen("color_string_probe3.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;

   Split("lead1", ",1,2");
   Split("lead2", ",,1,2");
   Split("lead3", ",,,");
   Split("mid_empty", "1,,2");
   Split("trail", "1,2,");
   Split("trail2", "1,2,,");
   Split("spaces_lead", "  ,1,2");
   Split("only_comma", ",");
   Split("empty", "");

   long cast_values[] = {
      2147483647, 2147483648, 4294967295, 4294967296,
      9223372036854775807, -2147483647, -2147483648,
      -2147483649, -4294967296
   };
   for(int i = 0; i < ArraySize(cast_values); i++)
   {
      long value = cast_values[i];
      string key = IntegerToString(i);
      W("cast.raw." + key, IntegerToString(value));
      W("cast.int." + key, IntegerToString((int)value));
      W("cast.uchar." + key, IntegerToString((int)((uchar)value)));
      W("cast.color." + key, ColorToString((color)value, false));
   }
   ulong cast_unsigned[] = {
      2147483648, 4294967295, 4294967296, 4294967297,
      9223372036854775808, 18446744073709551615
   };
   for(int i = 0; i < ArraySize(cast_unsigned); i++)
   {
      ulong value = cast_unsigned[i];
      string key = IntegerToString(i);
      W("ucast.raw." + key, (string)value);
      W("ucast.int." + key, IntegerToString((int)value));
      W("ucast.uchar." + key, IntegerToString((int)((uchar)value)));
      W("ucast.color." + key, ColorToString((color)value, false));
   }

   Token("space_0x10", " 0x10");
   Token("space_0x10_tail", " 0x10 ");
   Token("tab_0x10", "\t0x10");
   Token("space_minus_0x10", "  -0x10");
   Token("minus_space_0x10", "- 0x10");
   Token("plus_space_0x10", "+ 0x10");
   Token("x0x10", "x0x10");
   Token("abc0x10", "abc0x10");
   Token("a0xF", "a0xF");
   Token("00x10", "00x10");
   Token("0X10", "0X10");
   Token("space_0X10", " 0X10");
   Token("0x_plus_10", "0x+10");
   Token("0x_minus_10", "0x-10");
   Token("0xg", "0xg");
   Token("0x_a", "0xa");
   Token("0x_af", "0xaf");
   Token("0x_AF", "0xAF");
   Token("0x_apostrophe", "0x1'0");
   Token("0x_space", "0x 10");
   Token("0x_tab", "0x\t10");
   Token("two_digits_prefix", "a1b2");
   Token("digits_then_letter", "12a34");
   Token("dot_leading", ".5");
   Token("space_dot", " .5");
   Token("plus_hex_space", "+0x10");
   Token("minus_hex_space", "-0x10");
   Token("space_only", "   ");
   Token("tab_only", "\t");
   Token("comma_inside_second", "1,2,  ");

   W("done", "1");
   FileClose(g_file);
   Print("COLOR_STRING_PROBE3_DONE");
}
