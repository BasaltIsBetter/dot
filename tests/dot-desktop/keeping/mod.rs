use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use dot_api::{Hue, Journal, KeptSession, Memory, Recalled, Record};

use super::*;

const PATIENCE: Duration = Duration::from_secs(5);

#[derive(Debug, Default)]
pub(crate) struct Shelved {
    pub(crate) shelf: Shelf,
    pub(crate) alive: Option<Vec<KeptId>>,
    pub(crate) arranged: Vec<Arrangement>,
    pub(crate) journals: BTreeMap<KeptId, Vec<Record<'static>>>,
    pub(crate) memories: BTreeMap<KeptId, Vec<u8>>,
    pub(crate) flushes: u32,
    pub(crate) refuses: bool,
    pub(crate) panics: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct MemoryArchive {
    pub(crate) shelved: Arc<Mutex<Shelved>>,
}

#[derive(Debug)]
pub(crate) struct MemoryJournal {
    id: KeptId,
    shelved: Arc<Mutex<Shelved>>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct MemoryPrompts {
    pub(crate) loaded: Vec<String>,
    pub(crate) saved: Arc<Mutex<Vec<Vec<String>>>>,
}

impl MemoryArchive {
    pub(crate) fn with(shelf: Shelf) -> Self {
        let archive = Self::default();
        archive.shelved().shelf = shelf;
        archive
    }

    pub(crate) fn shelved(&self) -> std::sync::MutexGuard<'_, Shelved> {
        self.shelved.lock().unwrap()
    }
}

impl Archive for MemoryArchive {
    type Journal = MemoryJournal;

    fn restore(&self, alive: &[KeptId]) -> Shelf {
        let panics = self.shelved().panics;
        assert!(!panics, "the restore panics");
        let mut shelved = self.shelved();
        shelved.alive = Some(alive.to_vec());
        shelved.shelf.clone()
    }

    fn journal(&self, id: KeptId) -> MemoryJournal {
        MemoryJournal {
            id,
            shelved: Arc::clone(&self.shelved),
        }
    }

    fn arrange(&self, arrangement: &Arrangement) -> Result<(), ArchiveError> {
        let mut shelved = self.shelved();
        if shelved.refuses {
            return Err(ArchiveError("the disk is full".to_owned()));
        }
        shelved.arranged.push(arrangement.clone());
        Ok(())
    }
}

impl Journal for MemoryJournal {
    fn write(&mut self, record: &Record<'_>) -> Result<(), ArchiveError> {
        let mut shelved = self.shelved.lock().unwrap();
        if shelved.refuses {
            return Err(ArchiveError("the disk is full".to_owned()));
        }
        let owned = Record {
            at: record.at,
            happened: record.happened.clone().into_owned(),
        };
        shelved.journals.entry(self.id).or_default().push(owned);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), ArchiveError> {
        self.shelved.lock().unwrap().flushes += 1;
        Ok(())
    }

    fn keep_memory(&mut self, memory: &Memory<'_>) -> Result<(), ArchiveError> {
        self.shelved
            .lock()
            .unwrap()
            .memories
            .insert(self.id, memory.state.clone());
        Ok(())
    }

    fn recall_memory(&mut self) -> Option<Recalled> {
        let state = self.shelved.lock().unwrap().memories.get(&self.id)?.clone();
        Some(Recalled {
            state,
            history: Vec::new(),
        })
    }
}

impl PromptHistory for MemoryPrompts {
    fn load(&self) -> Vec<String> {
        self.loaded.clone()
    }

    fn save(&self, prompts: &[String]) -> Result<(), ArchiveError> {
        self.saved.lock().unwrap().push(prompts.to_vec());
        Ok(())
    }
}

pub(crate) fn wait_for<T>(received: &Receiver<T>) -> T {
    received.recv_timeout(PATIENCE).unwrap()
}

fn kept(id: u64) -> KeptSession {
    KeptSession {
        id: KeptId::new(id),
        name: None,
        hue: Hue::Cyan,
        folder: None,
        model: None,
        effort: None,
    }
}

type TestKeeping = Keeping<MemoryArchive, MemoryPrompts, Sender<KeptNews>>;

fn keeping(archive: MemoryArchive, prompts: MemoryPrompts) -> (TestKeeping, Receiver<KeptNews>) {
    let (sender, received) = mpsc::channel();
    (Keeping::new(Arc::new(archive), prompts, sender), received)
}

fn arrangement(ids: &[u64]) -> Arrangement {
    Arrangement {
        sessions: ids.iter().map(|id| kept(*id)).collect(),
        shown: ids.first().map(|id| KeptId::new(*id)),
    }
}

#[test]
fn restores_the_shelf_and_loads_the_prompts_once_started() {
    let shelf = Shelf {
        sessions: Vec::new(),
        shown: Some(KeptId::new(4)),
    };
    let archive = MemoryArchive::with(shelf.clone());
    let prompts = MemoryPrompts {
        loaded: vec!["older".to_owned()],
        ..MemoryPrompts::default()
    };
    let (mut keeping, received) = keeping(archive.clone(), prompts);

    keeping.start(vec![KeptId::new(9)]);
    let mut news = [wait_for(&received), wait_for(&received)];
    news.sort_by_key(|news| matches!(news, KeptNews::Prompts(_)));

    assert_eq!(
        news,
        [
            KeptNews::Restored(shelf),
            KeptNews::Prompts(vec!["older".to_owned()])
        ]
    );
    assert_eq!(archive.shelved().alive, Some(vec![KeptId::new(9)]));
}

#[test]
fn arranges_nothing_before_the_restore_has_landed() {
    let archive = MemoryArchive::default();
    let (mut keeping, received) = keeping(archive.clone(), MemoryPrompts::default());

    keeping.arrange(arrangement(&[1]));
    assert!(!keeping.has_restored());
    keeping.restored();
    keeping.arrange(arrangement(&[2]));
    assert_eq!(
        wait_for(&received),
        KeptNews::Arranged(Outcome {
            generation: 1,
            kept: true
        })
    );

    assert_eq!(archive.shelved().arranged, [arrangement(&[2])]);
    assert_eq!(keeping.last_arrangement(), Some(&arrangement(&[2])));
    assert!(keeping.has_restored());
}

#[test]
fn saves_no_prompt_before_the_kept_ones_are_loaded_nor_twice_the_same() {
    let prompts = MemoryPrompts::default();
    let (mut keeping, received) = keeping(MemoryArchive::default(), prompts.clone());
    let typed = vec!["fix it".to_owned()];

    keeping.keep_prompts(&typed, 1);
    keeping.loaded();
    keeping.keep_prompts(&typed, 1);
    assert_eq!(
        wait_for(&received),
        KeptNews::Saved(Outcome {
            generation: 1,
            kept: true
        })
    );
    keeping.keep_prompts(&typed, 1);
    drop(keeping);

    assert_eq!(*prompts.saved.lock().unwrap(), [typed]);
}

#[test]
fn an_older_write_never_lands_after_a_newer_one() {
    let done = Mutex::new(0);
    let mut written = Vec::new();

    let kept = [
        unless_outdated(&done, 2, || {
            written.push(2);
            Ok(())
        }),
        unless_outdated(&done, 1, || {
            written.push(1);
            Ok(())
        }),
        unless_outdated(&done, 3, || {
            Err(ArchiveError("the disk is full".to_owned()))
        }),
        unless_outdated(&done, 3, || {
            written.push(3);
            Ok(())
        }),
    ];

    assert_eq!(written, [2, 3]);
    assert_eq!(kept, [true, true, false, true]);
}

#[test]
fn a_restore_that_panics_is_told_apart_from_an_empty_shelf() {
    let archive = MemoryArchive::default();
    archive.shelved().panics = true;
    let (mut keeping, received) = keeping(archive, MemoryPrompts::default());

    keeping.start(Vec::new());
    let mut news = [wait_for(&received), wait_for(&received)];
    news.sort_by_key(|news| matches!(news, KeptNews::Prompts(_)));

    assert_eq!(news, [KeptNews::Unrestored, KeptNews::Prompts(Vec::new())]);
}

#[test]
fn an_arrangement_that_could_not_be_written_is_written_again_after_a_pause() {
    let archive = MemoryArchive::default();
    archive.shelved().refuses = true;
    let (mut keeping, received) = keeping(archive.clone(), MemoryPrompts::default());
    let now = Instant::now();
    keeping.restored();

    keeping.arrange(arrangement(&[1]));
    let KeptNews::Arranged(outcome) = wait_for(&received) else {
        panic!("not the news of an arrangement");
    };
    keeping.arranged(outcome, now);

    assert!(!outcome.kept);
    assert_eq!(keeping.last_arrangement(), None);
    assert!(!keeping.may_write(now));
    assert!(!keeping.may_write(now + RETRY / 2));
    assert!(keeping.may_write(now + RETRY));
    keeping.write_at_once();
    assert!(keeping.may_write(now));
}

#[test]
fn a_failure_already_overtaken_by_a_newer_write_changes_nothing() {
    let (mut keeping, _received) = keeping(MemoryArchive::default(), MemoryPrompts::default());
    let now = Instant::now();
    keeping.restored();
    keeping.arrange(arrangement(&[1]));
    keeping.arrange(arrangement(&[2]));

    keeping.arranged(
        Outcome {
            generation: 1,
            kept: false,
        },
        now,
    );
    keeping.arranged(
        Outcome {
            generation: 2,
            kept: true,
        },
        now,
    );

    assert_eq!(keeping.last_arrangement(), Some(&arrangement(&[2])));
    assert!(keeping.may_write(now));
}

#[test]
fn prompts_that_could_not_be_saved_are_saved_again_with_no_new_one() {
    let prompts = MemoryPrompts::default();
    let (mut keeping, received) = keeping(MemoryArchive::default(), prompts.clone());
    let now = Instant::now();
    let typed = vec!["fix it".to_owned()];
    keeping.loaded();
    keeping.keep_prompts(&typed, 1);
    let KeptNews::Saved(saved) = wait_for(&received) else {
        panic!("not the news of a save");
    };

    keeping.saved(
        Outcome {
            kept: false,
            ..saved
        },
        now,
    );
    keeping.keep_prompts(&typed, 1);
    keeping.finish();

    assert!(!keeping.may_write(now));
    assert_eq!(*prompts.saved.lock().unwrap(), [typed.clone(), typed]);
}

#[test]
fn finishing_waits_for_every_write() {
    let archive = MemoryArchive::default();
    let (mut keeping, _received) = keeping(archive.clone(), MemoryPrompts::default());
    keeping.restored();
    keeping.arrange(arrangement(&[3]));

    keeping.finish();

    assert_eq!(archive.shelved().arranged, [arrangement(&[3])]);
}

#[test]
fn numbers_each_write_after_the_one_before() {
    let mut written = Written::default();

    assert_eq!([written.next(), written.next(), written.next()], [1, 2, 3]);
}

#[test]
fn prompts_saved_well_are_neither_saved_again_nor_retried() {
    let prompts = MemoryPrompts::default();
    let (mut keeping, received) = keeping(MemoryArchive::default(), prompts.clone());
    let now = Instant::now();
    let typed = vec!["fix it".to_owned()];
    keeping.loaded();
    keeping.keep_prompts(&typed, 1);
    let KeptNews::Saved(saved) = wait_for(&received) else {
        panic!("not the news of a save");
    };

    keeping.saved(saved, now);
    keeping.keep_prompts(&typed, 1);
    keeping.finish();

    assert!(keeping.may_write(now));
    assert_eq!(*prompts.saved.lock().unwrap(), [typed]);
}
