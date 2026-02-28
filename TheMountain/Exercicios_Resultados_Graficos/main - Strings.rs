use std::time::Instant;

// Busca Sequencial Simples - Sempre percorre todo o vetor
fn busca_sequencial_simples(vetor: &[String],alvo:&str) -> (Option<usize>,usize)
 {
    let mut operacoes = 0;
    let mut resultado = None;

    for i in 0..vetor.len() {
        operacoes +=1;
        if vetor[i] == alvo{
            resultado = Some(i);
        }
    }
    (resultado, operacoes)
}

// Busca Sequencial com interrupção antecipada
fn busca_sequencial_interrompida(vetor: &[String],alvo:&str) -> (Option<usize>,usize)
{
    let mut operacoes = 0;

    for i in 0..vetor.len() {
        operacoes +=1;
        if vetor[i] == alvo {
            return(Some(i), operacoes);
        }    
    }
    (None, operacoes)
}

// Gera um vetor com Strings de 1 até n
fn gerar_vetor(tamanho:usize) -> Vec<String> {
    (1..=tamanho as i32).map(|x| x.to_string()).collect()
}

//Executa experimento comparativo entre os dois algoritmos
fn executar_experimento(tamanho:usize,alvo:&str) {
    let vetor = gerar_vetor(tamanho);

    println!("\n{}", "=".repeat(60));
    println!("Tamanho do vetor: {}", tamanho);
    println!("Elemento procurado: {}", alvo);
    println!("{}", "-".repeat(60));

    //Busca Sequencial Simples
    let inicio = Instant::now();
    let (resultado1,ops1) = busca_sequencial_simples(&vetor,alvo);
    let tempo1 = inicio.elapsed();

    println!("\n ◙ BUSCA SEQUENCIAL SIMPLES:");
    println!("Resultado: {:?}", resultado1);
    println!("Operações: {}", ops1);
    println!("Tempo {:?}", tempo1);

    //Busca Sequncial com Interrupção
    let inicio = Instant::now();
    let (resultado2,ops2) = busca_sequencial_interrompida(&vetor,alvo);
    let tempo2 = inicio.elapsed();

    println!("\n ◙ BUSCA SEQUENCIAL COM INTERRUPÇÃO :");
    println!("Resultado: {:?}", resultado2);
    println!("Operações: {}", ops2);
    println!("Tempo {:?}", tempo2);

    //Analise Comparativa
    println!("\n ☻ ANALISE COMPARATIVA:");
    println!("Diferença de operações: {} operações",ops1.saturating_sub(ops2));
    if tempo1 > tempo2{
        println!("Algoritmo com interrupção foi mais rápido");
    }else if tempo2 > tempo1{
        println!("Algoritmo simples foi mais rápido(provavelmente devido à variação)");
    }else {
        println!("Tempos praticamente iguais");
    }
    println!("{}", "=".repeat(60));
}


fn main() {
    println!("\n ♦ Experimento: Comparação de Algoritmos de busca\n");

    //Cenario 1: Elemento no inicio do vetor
    println!("\n ♦ Cenario 1: Elemento no inicio(melhor caso para interrupção)");
    executar_experimento(1_000,"5");
    executar_experimento(100_000,"5");
    executar_experimento(1_000_000,"5");

    //Cenario 2:Elemento no meio do vetor
    println!("\n ♦ Cenario 2: Elemento no meio do vetor");
    executar_experimento(1_000,"500");
    executar_experimento(100_000,"50_000");
    executar_experimento(1_000_000,"500_000");

    //Cenario 3: Elemento no final(pior caso)
    println!("\n ♦ Cenario 3: Elemento no final do vetor");
    executar_experimento(1_000,"1_000");
    executar_experimento(100_000,"100_000");
    executar_experimento(1_000_000,"1_000_000");

    //Cenario 4: Elemento não existe
    println!("\n ♦ Cenario 4:Elemento não existe no vetor )"); 
    executar_experimento(1_000,"-1");
    executar_experimento(100_000,"-1");
    executar_experimento(1_000_000,"-1");

    println!("\n ☻ Experimento Concluído! ☻ \n")
}

