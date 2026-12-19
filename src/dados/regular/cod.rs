//! Catálogo de erros do cálculo (`ProblemType`, doc seção 13.2) e o tipo `Erro` das regras de negócio.
//!
//! O mesmo `Erro` vira `ProblemDetail` HTTP (`/regime-geral`) ou `ErroDetalhe` por item (`/observabilidade`).

use super::super::erro::Falha;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Calculado,
    CalculoSimulado,
    NaoImplementado,
    Inconsistencia,
    Falha,
}

impl Estado {
    pub fn nome(self) -> &'static str {
        match self {
            Estado::Calculado => "CALCULADO",
            Estado::CalculoSimulado => "CALCULO_SIMULADO",
            Estado::NaoImplementado => "NAO_IMPLEMENTADO",
            Estado::Inconsistencia => "INCONSISTENCIA_ENTRADA",
            Estado::Falha => "FALHA_TECNICA",
        }
    }
}

/// Uma entrada do `ProblemType`: código, título, slug do `type`, campo padrão do ponteiro, estado e status HTTP.
pub struct Cod {
    pub codigo: &'static str,
    pub titulo: &'static str,
    pub slug: &'static str,
    pub campo: Option<&'static str>,
    pub estado: Estado,
    pub status: u16,
}

macro_rules! cod {
    ($n:ident, $c:expr, $t:expr, $s:expr, $campo:expr, $est:ident, $st:expr) => {
        pub static $n: Cod =
            Cod { codigo: $c, titulo: $t, slug: $s, campo: $campo, estado: Estado::$est, status: $st };
    };
}

cod!(REG001, "REG-001", "NCM e NBS informadas simultaneamente", "ncm-nbs-simultaneas", None, Inconsistencia, 422);
cod!(REG002, "REG-002", "NCM não encontrada", "ncm-nao-encontrada", Some("ncm"), Inconsistencia, 404);
cod!(REG003, "REG-003", "NBS não encontrada", "nbs-nao-encontrada", Some("nbs"), Inconsistencia, 404);
cod!(REG004, "REG-004", "Situação tributária não encontrada", "situacao-tributaria-nao-encontrada", Some("cst"), Inconsistencia, 404);
cod!(REG005, "REG-005", "Classificação tributária não encontrada", "classificacao-tributaria-nao-encontrada", Some("cClassTrib"), Inconsistencia, 404);
cod!(REG006, "REG-006", "Classificação tributária não vinculada à situação tributária", "classificacao-tributaria-nao-vinculada-situacao-tributaria", Some("cClassTrib"), Inconsistencia, 422);
cod!(REG007, "REG-007", "Erro de nomenclatura", "erro-nomenclatura", Some("ncm"), Inconsistencia, 422);
cod!(REG008, "REG-008", "Tratamento de classificação não encontrado", "tratamento-classificacao-nao-encontrado", Some("cClassTrib"), Inconsistencia, 404);
cod!(REG009, "REG-009", "Grupo de tributação regular não informado", "grupo-tributacao-regular-nao-informado", Some("tributacaoRegular"), Inconsistencia, 422);
cod!(REG010, "REG-010", "Incompatibilidade com suspensão", "incompatibilidade-suspensao", Some("tributacaoRegular/cClassTrib"), Inconsistencia, 422);
cod!(REG011, "REG-011", "NCM não vinculada", "ncm-nao-vinculada", Some("ncm"), Inconsistencia, 422);
cod!(REG012, "REG-012", "NBS não vinculada", "nbs-nao-vinculada", Some("nbs"), Inconsistencia, 422);
cod!(REG013, "REG-013", "Dados do Imposto Seletivo não informados", "dados-imposto-seletivo-nao-informados", Some("impostoSeletivo"), Inconsistencia, 422);
cod!(REG015, "REG-015", "NCM completo não informado", "ncm-completo-nao-informado", Some("ncm"), Inconsistencia, 422);
cod!(REG016, "REG-016", "NBS completo não informado", "nbs-completo-nao-informado", Some("nbs"), Inconsistencia, 422);
cod!(REG018, "REG-018", "Município não pertencente à UF", "municipio-nao-pertencente-uf", None, Inconsistencia, 422);
cod!(REG019, "REG-019", "Município não encontrado", "municipio-nao-encontrado", None, Inconsistencia, 404);
cod!(REG020, "REG-020", "UF não encontrada", "uf-nao-encontrada", None, Inconsistencia, 404);
cod!(REG021, "REG-021", "Data do fato gerador não informada", "fato-gerador-nao-informada", None, Inconsistencia, 400);
cod!(REG023, "REG-023", "Erro genérico de validação", "erro-generico-validacao", None, Inconsistencia, 422);
cod!(REG024, "REG-024", "Campo inválido", "campo-invalido", None, Inconsistencia, 400);
cod!(REG025, "REG-025", "Base de cálculo não informada", "base-calculo-nao-informada", Some("baseCalculo"), Inconsistencia, 422);
cod!(REG026, "REG-026", "Base de cálculo inconsistente", "base-calculo-inconsistente", Some("baseCalculo"), Inconsistencia, 422);
cod!(REG027, "REG-027", "Base de cálculo menor que a base de cálculo do Imposto Seletivo", "base-calculo-menor-base-calculo-imposto-seletivo", Some("baseCalculo"), Inconsistencia, 422);
cod!(REG028, "REG-028", "Tipo de documento fiscal não encontrado", "tipo-documento-fiscal-nao-encontrado", Some("tpDoc"), Inconsistencia, 422);
cod!(REG029, "REG-029", "Classificação tributária não vinculada ao tipo de documento", "classificacao-tributaria-nao-vinculada-tipo-documento", Some("cClassTrib"), Inconsistencia, 422);
cod!(REG030, "REG-030", "Nomenclatura incompatível com o tipo de documento", "nomenclatura-incompativel-tipo-documento", None, Inconsistencia, 422);
cod!(REG031, "REG-031", "Nomenclatura não permitida para o tipo de documento", "nomenclatura-nao-permitida-tipo-documento", None, Inconsistencia, 422);
cod!(REG032, "REG-032", "Imposto Seletivo não admitido pelo tipo de documento", "imposto-seletivo-nao-admitido-tipo-documento", Some("impostoSeletivo"), Inconsistencia, 422);
cod!(REG033, "REG-033", "Nomenclatura obrigatória não informada", "nomenclatura-obrigatoria-nao-informada", None, Inconsistencia, 422);
cod!(REG034, "REG-034", "Base de cálculo inconsistente", "base-calculo-inconsistente", Some("baseCalculo"), Inconsistencia, 422);
cod!(REG035, "REG-035", "Alíquota do Imposto Seletivo não informada", "aliquota-imposto-seletivo-nao-informada", Some("aliquotasNominais/impostoSeletivo"), Inconsistencia, 422);
cod!(REG036, "REG-036", "Alíquotas nominais informadas indevidamente", "aliquotas-nominais-informadas-indevidamente", Some("aliquotasNominais"), Inconsistencia, 422);
cod!(REG037, "REG-037", "Alíquotas nominais não informadas", "aliquotas-nominais-nao-informadas", Some("aliquotasNominais"), Inconsistencia, 422);
cod!(CAL001, "CAL-001", "Alíquota não encontrada", "aliquota-nao-encontrada", None, Falha, 404);
cod!(CAL005, "CAL-005", "Alíquota negativa", "aliquota-negativa", None, Falha, 422);
cod!(CAL006, "CAL-006", "Tipo de alíquota desconhecido", "tipo-aliquota-desconhecido", None, Falha, 422);
cod!(CAL007, "CAL-007", "Classificação tributária em desenvolvimento", "erro-falta-implementacao", Some("cClassTrib"), NaoImplementado, 422);
cod!(CAL008, "CAL-008", "Erro no avaliador de expressão aritmética", "erro-avaliador-expressao", None, Falha, 422);
cod!(CAL009, "CAL-009", "Tratamento tributário não encontrado", "tratamento-tributario-nao-encontrado", None, Falha, 404);
cod!(CAL010, "CAL-010", "Percentual de redução não encontrado", "percentual-reducao-nao-encontrado", None, Falha, 404);
cod!(CAL011, "CAL-011", "Fundamentação não encontrada", "fundamentacao-nao-encontrada", None, Falha, 404);

/// Exceção sem `codigoErro` (NPE, `RuntimeException`...): 500 `Erro de sistema não previsto`; na observabilidade vira CAL-999.
cod!(GENERICO, "", "Erro de sistema não previsto", "erro-de-sistema-nao-previsto", None, Falha, 500);
/// Falha de Bean Validation: 400 com `title` próprio e o slug de `ERRO_SISTEMA`.
cod!(VALIDACAO, "", "Campos inválidos.", "erro-de-sistema-nao-previsto", None, Inconsistencia, 400);
/// Corpo ilegível (`HttpMessageNotReadable`): 400 `Erro de sistema não previsto`.
cod!(ILEGIVEL, "", "Erro de sistema não previsto", "erro-de-sistema-nao-previsto", None, Inconsistencia, 400);

/// Todos os códigos com título e slug próprios, para converter `Falha` (camada de dados) por slug.
static POR_SLUG: [&Cod; 42] = [
    &REG001, &REG002, &REG003, &REG004, &REG005, &REG006, &REG007, &REG008, &REG009, &REG010, &REG011, &REG012,
    &REG013, &REG015, &REG016, &REG018, &REG019, &REG020, &REG021, &REG023, &REG024, &REG025, &REG026, &REG027,
    &REG028, &REG029, &REG030, &REG031, &REG032, &REG033, &REG034, &REG035, &REG036, &REG037, &CAL001, &CAL005,
    &CAL006, &CAL007, &CAL008, &CAL009, &CAL010, &CAL011,
];

/// Erro de negócio: código do catálogo e a mensagem da exceção (`None` = exceção sem mensagem).
pub struct Erro {
    pub cod: &'static Cod,
    pub detail: Option<String>,
}

impl Erro {
    pub fn novo(cod: &'static Cod, detail: String) -> Erro {
        Erro { cod, detail: Some(detail) }
    }

    /// `RuntimeException(msg)`: 500.
    pub fn sistema(msg: &str) -> Erro {
        Erro { cod: &GENERICO, detail: Some(msg.to_string()) }
    }

    /// `NullPointerException` sem mensagem: 500 sem `detail`.
    pub fn npe() -> Erro {
        Erro { cod: &GENERICO, detail: None }
    }
}

impl From<Falha> for Erro {
    fn from(f: Falha) -> Erro {
        match f {
            Falha::Projeto { path, detail, .. } => match POR_SLUG.iter().find(|c| c.slug == path) {
                Some(c) => Erro::novo(c, detail),
                None => Erro::sistema(&detail),
            },
            Falha::Spring { detail, .. } => Erro::sistema(&detail),
            Falha::SemCorpo => Erro::npe(),
        }
    }
}
