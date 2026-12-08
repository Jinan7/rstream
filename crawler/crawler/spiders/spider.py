import scrapy
from crawler.items import MovieItem

class IMDBSpider(scrapy.Spider):

    name = "rotten-tomatoes"
    start_urls = [
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:action",
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:adventure",
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:crime",
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:drama",
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:comedy",
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:anime",
        "https://www.rottentomatoes.com/browse/movies_at_home/genres:animation"
    ]

    def parse(self, response):
        paths = response.css(".js-tile-link::attr(href)").getall()

        for path in paths:
            if path is not None:
                info_page = response.urljoin(path)
                yield scrapy.Request(info_page, callback=self.parse_info_page)
                
        

    def parse_info_page(self, response):

        title = response.css(".media-hero-wrap media-hero:nth-child(2) rt-text:nth-child(5)::text").get().strip()
        summary = response.css(".synopsis-wrap rt-text:nth-child(2)::text").get(default="").strip()
        # pg_rating = response.xpath("//div[has-class('category-wrap')][contains(.//dt/rt-text/text(), 'Rating')]/dd/rt-text/text()").get(default="").strip()
        release_date = response.xpath("//div[has-class('category-wrap')][contains(.//dt/rt-text/text(), 'Release Date (Streaming)')]/dd/rt-text/text()").get(default="").strip()
        duration = response.xpath("//div[has-class('category-wrap')][contains(.//dt/rt-text/text(), 'Runtime')]/dd/rt-text/text()").get(default="").strip()
        rating = response.css(".media-scorecard media-scorecard:nth-child(1) rt-text:nth-child(7)::text").get(default="").strip()
        directors = response.xpath("//div[has-class('category-wrap')][contains(.//dt/rt-text/text(), 'Director')]/dd/rt-link/text()").getall()
        writers = response.xpath("//div[has-class('category-wrap')][contains(.//dt/rt-text/text(), 'Screenwriter')]/dd/rt-link/text()").getall()
        genres = response.xpath("//div[has-class('category-wrap')][contains(.//dt/rt-text/text(), 'Genre')]/dd/rt-link/text()").getall()
        stars = response.xpath("//div/p[has-class('role')]/parent::*/p[has-class('name')]/text()").getall()[1:]
        portrait_url = response.xpath("//media-scorecard/rt-img/@src").get()
        banner_url = response.xpath("//media-hero/rt-img/@src").get().split(',')[1]
        yield MovieItem (
            title=title,
            release_date=release_date,
            duration=duration,
            rating=rating,
            directors=directors,
            writers=writers,
            genres=genres,
            stars=stars,
            summary=summary,
            banner_url=banner_url,
            image_urls=[portrait_url]
        )

   