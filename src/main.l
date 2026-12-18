%{
#include <stdio.h>
#include <stdlib.h>
#include "limbaj.tab.h"
%}
%option noyywrap
%%
"int"|"float"|"char"|"string" {yylval.string = strdup(yytext);return TYPE;}
"begin_progr" {return BGIN;}
"end_progr" {return END;}
[a-zA-Z][a-zA-Z0-9]* {yylval.string = strdup(yytext); return ID;}
":=" {return ASSIGN;}
[0-9]+"."[0-9]+ {yylval.fval = atof(yytext); return FNR;}
[0-9]+ {yylval.ival = atoi(yytext); return NR;}
[ \t] ;
\n {yylineno++;}
. {return yytext[0];}


