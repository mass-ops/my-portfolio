use leptos::{html::div, prelude::*, svg::view};



fn main(){
    leptos::mount::mount_to_body(APP);
}
static ITEMS:&[(&'static str,&'static str)]=&[
    ("/assets/Coding.png","coding"),
    ("/assets/python.svg","python"),
    ("/assets/rust.svg","rust"),
    ("/assets/nvidia.svg","nvidia"),
    ("/assets/html5.svg","html")


];
static CARDS:&[(&'static str,&'static str)]=&[
    (
        "Academic Path",
        "Master 2 in Electrical & Telecommunications Engineering (16/20 GPA, graduating June 2027), progressing into a 4-year PhD focused on Reinforcement Learning for agentic telecom network supervision.",
    ),
    (
        "RF & Wireless Engineering",
        "Strong foundation in Electromagnetics, Maxwell's equations, Smith Charts, antenna systems, and multiplexing schemes (TDMA, FDMA, CDMA, OFDM), including 4G and Massive MIMO H-matrix channel modeling.",
    ),
    (
        "Systems & Web Programming",
        "Proficient in Rust for parallel computing (Rayon), desktop automation, and backend services (Axum), alongside component-based frontend development with Dioxus.",
    ),
    (
        "AI & Security",
        "Hands-on experience implementing Q-tables and Deep Q-Networks (DQN) for autonomous network agents, plus applied cryptography work with Elliptic Curve Cryptography (ECC).",
    ),
    (
        "Languages & Credentials",
        "Fluent in English (IELTS Band 7.0 on first attempt) with verified English academic transcripts, ready for international research collaboration.",
    ),
];

fn APP()->impl IntoView{


    view! {
        <NAV></NAV>
        <INFINTE_SCROLL></INFINTE_SCROLL>
        <MainSec></MainSec>
        <SKILLS></SKILLS>
        <FOOTER></FOOTER>
        
        
    }
}


fn INFINTE_SCROLL()->impl IntoView{



    view! {
        <div class="courasoul">
            {(0..3).map(|_|{
                view! {
                    <div class="slide">
                    {ITEMS.iter().map(|(icon,label)|{
                        view! {
                            <div><img src=*icon alt=*label/></div>
                        }
                    })
                .collect_view()}
                    
                    </div>
                }
            }
            ).collect_view()

            }
        </div>

    }




}


fn NAV()->impl IntoView{
    let title=RwSignal::new("welcome to my page");

    view!{
        <nav class="navbar">
            <div class="container">
                <div>
                    <h1>{title.get()}</h1>
                </div>


            </div>
        
        </nav>
    }
}
fn SKILLS()-> impl IntoView{
    view! {
        <div class="main">
            {
                view! {
                    <div class="cards">
                    <h1><span>"My Skills"</span></h1>
                    <div class="line"></div>
                    {CARDS.iter().enumerate().map(|(i,(title,desc))|{
                        view! {
                            <div class={if i%2==0{"card even"} else{"card odd"}}>
                                <div class="title">{*title}</div>
                                <div class="desc">{*desc}</div>
                            </div>
                            }


                    }).collect_view()   
                    }
                    </div>
                }

        }
        </div>
    }
}
fn MainSec() -> impl IntoView {
    view! {
        <section class="mainsec">
            <div class="me">
                <img src="/assets/62c53485-9884-4b28-a67c-f841d933ac0a.jfif" alt="My portrait"/>
            </div>
            <div class="about">
                <h1>"Who am I?"</h1>
                <p>"Hi, I'm Benatia Massyl Mohamed El-mehdi. I have a background in telecommunications, which taught me to think in terms of signals: what goes in, how it gets transformed, and what comes out. I bring the same mindset to software. I enjoy building things in Rust, from backend services with Axum to web interfaces with Leptos, and styling them with CSS until they feel right. On the research side, I'm interested in machine learning for telecom, especially reinforcement learning, and I've been studying topics such as LDPC coding and cryptography. I like understanding how things work from the ground up, then turning that understanding into something that actually runs.
                "</p>
            </div>
        </section>
    }
}
fn FOOTER()->impl IntoView{
    view! {
        <footer class="footer">
            <div class="footer-about">
                <h2>"MASS"</h2>
                <p>"Telecom background, this web site was built with leptos rust"</p>
            </div>
            <div class="contacts">
                <a href="mailto:beatiamassyl@gmail.com">"Email"</a>
                <a href="https://github.com/mass-ops" target="_blank" rel="noopener noreferrer">"GitHub"</a>
                <a href="https://linkedin.com/in/your-username" target="_blank" rel="noopener noreferrer">"LinkedIn"</a>
            </div>
            <p class="copy">"© 2026 MASS"</p>
        </footer>
    }
}