%code requires {
#include "SymTable.h"
#include "Analyzer.h"
}
%{
#include <iostream>
#include <vector>
extern FILE* yyin;
extern char* yytext;
extern int yylineno;
extern int yylex();
void yyerror(const char * s);
class SymTable* current;
class Analyzer* analyzer;
%}
%union {
     char* string;
     int ival;
     float fval;
     Type  type;
}
%token  BGIN END ASSIGN
%token<string> ID TYPENAME
%token<ival> NR
%token<fval> FNR
%start progr
%%
progr :  declarations main {if (analyzer->errors() == 0) cout<< "The program is correct!" << endl;}
      ;

declarations : decl
	      |  declarations decl
	      ;

/* in scope-ul global: declaratii de variabile si de functii */
decl       :  var_decl
           |  func_decl
           ;

var_decl   :  ID ':' type ';'                     { analyzer->declareVar($2, $1); }
           ;

func_decl  :  TYPE ID '(' list_param ')' ';'  { analyzer->declareFunc($1, $2, $4); }
           ;

list_param : TYPE ID                  { $$ = new ParamList(); $$->add($1, $2); }
            | list_param ',' TYPE ID  { $$ = $1; $$->add($3, $4); }
            ;

type : ID
       | type_literal
       ;

record_type : RECORD_TYPE '(' record_type_params ')'  '=' '|' id_list '|'
             ;

id_list : ID | ID ',' id_list ;
record_type_params : type_literal
                     | type_literal "," record_type_params
                     ;

type_literal : INT_TYPE
               | STRING_TYPE


/* Intrarea intr-un scope nou: actiunea din mijlocul regulii se executa imediat
   dupa ce parserul a citit begin_progr, adica INAINTE de declaratiile si
   instructiunile blocului; iesirea din scope, la reducerea regulii (dupa end_progr). */
main : BGIN { analyzer->enterScope("main"); }
       list END { analyzer->exitScope(); }
     ;

list :  statement ';'
     | list statement ';'
     | list var_decl;
     | var_decl;
     ;

statement: ID ASSIGN ID              
         | ID ASSIGN NR              
         | ID ASSIGN FNR             
         | ID '(' call_list ')'      
         ;

call_list : NR | '"' ID '"'
           | call_list ',' NR | call_list ',' '"' ID '"'
           ;
%%
void yyerror(const char * s){
     cout << "error:" << s << " at line: " << yylineno << endl;
}

int main(int argc, char** argv){
     yyin=fopen(argv[1],"r");
     current = new SymTable("global");
     analyzer = new Analyzer(current);
     yyparse();
     cout << "Variables:" <<endl;
     analyzer->printTables();
     delete analyzer;
     delete current;
}
