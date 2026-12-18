#pragma once
#include <vector>
#include "SymTable.h"

// Verificarile semantice. Erorile sunt afisate cu linia curenta (yylineno).
class Analyzer {
    SymTable* table;                 // scope-ul curent
    vector<SymTable*> tables;        // toate scope-urile, in ordinea crearii
    int errorCount = 0;
    void error(const string& msg);
public:
    Analyzer(SymTable* global) : table(global) { tables.push_back(global); }
    ~Analyzer() { for (size_t i = 1; i < tables.size(); i++) delete tables[i]; }  // global e sters in main
    int errors() const { return errorCount; }

    // scope-uri: apelate din gramatica la intrarea / iesirea dintr-un bloc
    void enterScope(const string& name);
    void exitScope();
    void printTables();

    // declaratii: verifica daca simbolul este definit de 2 ori (in scope-ul curent)
    void declareVar(const TypeInfo type_info, const string& name);
    void declareFunc(const TypeInfo type_info, const string& name);

};
