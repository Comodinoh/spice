#include "Analyzer.h"
#include "SymTable.h"

extern int yylineno;

void Analyzer::error(const string& msg) {
    cout << "error at line " << yylineno << ": " << msg << endl;
    errorCount++;
}

void Analyzer::enterScope(const string& name) {
    cout << "[line " << yylineno << "] enter scope " << name << endl;
    table = new SymTable(name, table);   // noul scope are ca parinte scope-ul curent
    tables.push_back(table);
}

void Analyzer::exitScope() {
    cout << "[line " << yylineno << "] exit scope " << table->getName() << endl;
    table = table->parent;               // tabela ramane in `tables`, pentru afisare
}

void Analyzer::printTables() {
    for (SymTable* t : tables) t->printVars();
}

TypeInfo* createTypeInfo(string type) {
    if (type == "int") {
        return new TypeInfo{
            .type = Type::Int,
            .as = {.Int = new TypeInfoInt{}}
        };
    }
    if (type == "string") {
        return new TypeInfo{
            .type = Type::String,
            .as = {.String = new TypeInfoString{}}
        };
    }

    if 
}

void Analyzer::declareVar(string type, const string& name) {
    auto info = createTypeInfo(type);
    if (table->existsId(name)) {
        error("'" + name + "' is already defined");
        return;
    }
    table->addVar(*info, name);
}

void Analyzer::declareFunc(const TypeInfo type_info, const string& name) {
    if (table->existsId(name))
        error("'" + name + "' is already defined");
    else
        table->addFunc(type_info, name);
}





