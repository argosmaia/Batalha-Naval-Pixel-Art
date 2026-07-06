//! Gerenciador de sessão P2P — comunicação peer-to-peer baseada em TCP.
//!
//! A sessão suporta os papéis de host (escutar) e convidado/guest (conectar).
//! As mensagens são enviadas/recebidas em uma thread de E/S bloqueante; o loop de jogo
//! se comunica com esta thread por meio de canais `std::sync::mpsc`.
//!
//! # Modelo de concorrência
//! - Uma thread de leitura dedicada drena o fluxo TCP e encaminha as mensagens
//!   ao loop de jogo através de um `mpsc::Receiver<NetMessage>`.
//! - O loop de jogo envia mensagens para a metade de escrita via um
//!   `mpsc::Sender<NetMessage>`, consumido por uma thread de escrita dedicada.
//! - Isso mantém o loop do jogo não bloqueante.

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};
use anyhow::Result;
use crate::networking::protocol::{self, NetMessage};

/// Uma sessão P2P ativa com um peer remoto.
pub struct P2pSession {
    /// Envia mensagens de saída por meio deste canal.
    pub outgoing: Sender<NetMessage>,
    /// Recebe mensagens de entrada do oponente por meio deste canal.
    pub incoming: Receiver<NetMessage>,
}

impl P2pSession {
    /// Hospeda uma sessão: escuta em `addr` por uma conexão de entrada.
    ///
    /// Esta chamada é **bloqueante** até que um peer se conecte.
    pub fn host(addr: &str) -> Result<Self> {
        log::info!("[Rede] Hospedando em {} — aguardando peer...", addr);
        let listener = TcpListener::bind(addr)?;
        let (stream, peer_addr) = listener.accept()?;
        log::info!("[Rede] Peer conectado de {}", peer_addr);
        Ok(Self::from_stream(stream))
    }

    /// Entra em uma sessão: conecta-se a um host em `addr`.
    pub fn join(addr: &str) -> Result<Self> {
        log::info!("[Rede] Conectando a {}...", addr);
        let stream = TcpStream::connect(addr)?;
        log::info!("[Rede] Conectado a {}", addr);
        Ok(Self::from_stream(stream))
    }

    /// Constrói a sessão a partir de um fluxo TCP estabelecido.
    fn from_stream(stream: TcpStream) -> Self {
        let read_stream = stream.try_clone().expect("Falha ao clonar fluxo TCP");
        let write_stream = stream;

        let (in_tx, in_rx) = mpsc::channel::<NetMessage>();
        let (out_tx, out_rx) = mpsc::channel::<NetMessage>();

        // Thread de leitura
        thread::spawn(move || {
            let reader = BufReader::new(read_stream);
            for line in reader.lines() {
                match line {
                    Ok(l) => match protocol::decode(&l) {
                        Ok(msg) => {
                            log::debug!("[Rede] Recebido: {:?}", msg);
                            if in_tx.send(msg).is_err() {
                                break;
                            }
                        }
                        Err(e) => log::warn!("[Rede] Erro de decodificação: {}", e),
                    },
                    Err(e) => {
                        log::error!("[Rede] Erro de leitura: {}", e);
                        break;
                    }
                }
            }
            log::info!("[Rede] Thread de leitura finalizando");
        });

        // Thread de escrita
        thread::spawn(move || {
            let mut writer = write_stream;
            for msg in out_rx {
                match protocol::encode(&msg) {
                    Ok(bytes) => {
                        if writer.write_all(&bytes).is_err() {
                            break;
                        }
                    }
                    Err(e) => log::error!("[Rede] Erro de codificação: {}", e),
                }
                log::debug!("[Rede] Enviado: {:?}", msg);
            }
            log::info!("[Rede] Thread de escrita finalizando");
        });

        Self {
            outgoing: out_tx,
            incoming: in_rx,
        }
    }

    /// Polling não bloqueante: retorna `Some(msg)` se houver mensagem disponível.
    pub fn try_recv(&self) -> Option<NetMessage> {
        self.incoming.try_recv().ok()
    }

    /// Envia uma mensagem para o peer.
    pub fn send(&self, msg: NetMessage) -> Result<()> {
        self.outgoing.send(msg)
            .map_err(|e| anyhow::anyhow!("Canal fechado: {}", e))
    }

    /// Recebimento bloqueante com tempo limite (timeout).
    pub fn recv_timeout(&self, dur: Duration) -> Option<NetMessage> {
        self.incoming.recv_timeout(dur).ok()
    }
}
