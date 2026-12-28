// Original StringToColor parser probe: names, whitespace, signs, separators, bases and overflow.
int g_file = INVALID_HANDLE;
void W(const string name, const string value)
{
   FileWriteString(g_file, name + "=" + value + "\r\n");
}
string ShowColor(const color c)
{
   return ColorToString(c, false) + "/" + ColorToString(c, true);
}
void S(const string name, const string text)
{
   W(name, ShowColor(StringToColor(text)));
}
void OnStart()
{
   g_file = FileOpen("color_string_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE)
      return;

   // Names and whitespace.
   S("name.red", "clrRed");
   S("name.upper", "CLRRED");
   S("name.lower", "clrred");
   S("name.mixed", "cLrReD");
   S("name.leading_space", " clrRed");
   S("name.trailing_space", "clrRed ");
   S("name.surrounded", " clrRed ");
   S("name.comma_suffix", "clrRed,0,0");
   S("name.alias_cyan", "clrCyan");
   S("name.alias_magenta", "clrMagenta");
   S("name.upper_alias", "CLRMAGENTA");
   S("name.plain_red", "Red");
   S("name.none", "clrNope");
   S("name.empty", "");
   S("name.space", "   ");

   // Whitespace and separators.
   S("ws.rgb_spaced", "  255  ,  0  ,  0  ");
   S("ws.rgb_tabs", "255,\t16,\t32");
   S("ws.only_spaces", ",,  ");
   S("ws.leading_comma", ",1,2");
   S("ws.trailing_comma", "1,2,");
   S("ws.double_comma", "1,,3");
   S("ws.triple_comma", "1,,,4");
   S("ws.four_components", "1,2,3,4");
   S("ws.semicolon", "255;0;0");
   S("ws.space_sep", "255 0 0");
   S("ws.tab_sep", "16\t32\t255");
   S("ws.newline_sep", "16\n32\n255");
   S("ws.leading_spaces_component", " 1 , 2 , 3 ");

   // Signs.
   S("sign.plus", "+5,0,0");
   S("sign.plus_space", "+ 5,0,0");
   S("sign.minus_space", "- 5,0,0");
   S("sign.space_minus", " -5,0,0");
   S("sign.space_plus", "  +5,0,0");
   S("sign.double_minus", "--5,0,0");
   S("sign.double_plus", "++5,0,0");
   S("sign.minus_plus", "-+5,0,0");
   S("sign.plus_minus", "+-5,0,0");
   S("sign.neg_second", "1,-2,3");
   S("sign.neg_second_300", "1,-300,3");
   S("sign.neg_second_256", "1,-256,3");
   S("sign.neg_second_1", "1,-1,3");
   S("sign.neg_third", "1,2,-3");
   S("sign.neg_third_300", "1,2,-300");
   S("sign.neg_all", "-1,-2,-3");
   S("sign.neg_all_300", "-300,-300,-300");
   S("sign.neg_zero", "-0,0,0");
   S("sign.neg_hex_first", "-0x10,0,0");
   S("sign.neg_hex_second", "1,-0x10,0");
   S("sign.hex_after_minus", "0x-10,0,0");

   // Bases, punctuation and numeric prefixes.
   S("num.hex_lower", "0x1a,0x20,0xff");
   S("num.hex_upper_x", "0X1A,0X20,0XFF");
   S("num.hex_empty", "0x,0x,0x");
   S("num.hex_suffix", "0x10foo,1,2");
   S("num.hex_mixed", "0x1G,2,3");
   S("num.binary", "0b11,0b10,0b1");
   S("num.octal_prefix", "0o17,0o20,0o30");
   S("num.leading_zero", "010,020,030");
   S("num.decimal_point", "1.9,2.9,3.9");
   S("num.exponent", "1e2,2e2,3e2");
   S("num.trailing_text", "12abc,2x,3z");
   S("num.underscore", "1_0,2_0,3_0");
   S("num.hash_prefix", "#10,20,30");
   S("num.hash_single", "#00FF2010");
   S("num.paren", "(1),(2),(3)");
   S("num.percent", "50%,60%,70%");

   // Overflow and masks.
   S("ovf.256", "256,0,0");
   S("ovf.300", "300,2,3");
   S("ovf.65535", "65535,0,0");
   S("ovf.65536", "65536,0,0");
   S("ovf.intmax", "2147483647,0,0");
   S("ovf.intmin_neg", "-2147483648,0,0");
   S("ovf.intmin_plus1_neg", "-2147483649,0,0");
   S("ovf.uintmax", "4294967295,0,0");
   S("ovf.uintmax_plus1", "4294967296,0,0");
   S("ovf.uintmax_plus2", "4294967297,0,0");
   S("ovf.longmax", "9223372036854775807,0,0");
   S("ovf.longmin_neg", "-9223372036854775808,0,0");
   S("ovf.ulongmax", "18446744073709551615,0,0");
   S("ovf.ulongmax_plus1", "18446744073709551616,0,0");
   S("ovf.hex_uintmax", "0xFFFFFFFF,0,0");
   S("ovf.hex_uintmax_plus1", "0x100000000,0,0");
   S("ovf.hex_ulongmax", "0xFFFFFFFFFFFFFFFF,0,0");
   S("ovf.hex_ulongmax_plus1", "0x10000000000000000,0,0");
   S("ovf.hex_neg_min", "-0x8000000000000000,0,0");

   W("done", "1");
   FileClose(g_file);
   Print("COLOR_STRING_PROBE_DONE");
}
