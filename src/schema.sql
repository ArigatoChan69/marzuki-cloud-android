BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY,val TEXT NOT NULL);
INSERT OR IGNORE INTO kv VALUES ('wifi','1'),('saver','1'),('battery','15'),('haptic','1'),('complete','1'),('failure','1'),('warning','1'),('reconnect','1'),('background','1'),('wall','Misty Mountains'),('fallback','Documents');
CREATE TABLE IF NOT EXISTS sources(uri TEXT PRIMARY KEY,label TEXT,mapping TEXT DEFAULT '',mode TEXT DEFAULT 'baseline',enabled INTEGER DEFAULT 1,issue TEXT DEFAULT '');
CREATE TABLE IF NOT EXISTS seen(src TEXT,uri TEXT,size INTEGER,mtime INTEGER,PRIMARY KEY(src,uri));
CREATE TABLE IF NOT EXISTS folder(path TEXT PRIMARY KEY,id TEXT UNIQUE,parent TEXT,link TEXT DEFAULT '',created TEXT DEFAULT '',favorite INTEGER DEFAULT 0,recent INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS jobs(
 id INTEGER PRIMARY KEY,src TEXT,uri TEXT,name TEXT,mime TEXT,size INTEGER,mtime INTEGER,day TEXT,category TEXT,
 digest TEXT DEFAULT '',remote TEXT DEFAULT '',parent TEXT DEFAULT '',session TEXT DEFAULT '',sent INTEGER DEFAULT 0,
 state TEXT DEFAULT 'Waiting for file completion',attempts INTEGER DEFAULT 0,due INTEGER DEFAULT 0,
 link TEXT DEFAULT '',completed INTEGER DEFAULT 0,hidden INTEGER DEFAULT 0,force INTEGER DEFAULT 0,
 speed INTEGER DEFAULT 0,recent INTEGER DEFAULT 0);
CREATE INDEX IF NOT EXISTS content ON jobs(digest,state);
CREATE INDEX IF NOT EXISTS scheduling ON jobs(completed,due);
CREATE INDEX IF NOT EXISTS activity ON jobs(day,category,completed);
CREATE INDEX IF NOT EXISTS origin ON jobs(uri,size,mtime);
PRAGMA user_version=1;
COMMIT;
